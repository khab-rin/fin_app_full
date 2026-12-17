use tokio::time::Duration;

use shared_lib::{ProcessError, Status, LL};
use shared_lib::primitives::frozen::text::{CompInn, Kpp};
use shared_lib::service::parsers::dadata::implements::*;

use crate::config::BackApiState;

pub async fn get_dadata_metadata(
    state: &BackApiState, 
    comp_inn: &CompInn, 
    kpp: &Kpp
) -> Result<Option<CtrprtyMetadata>, Status> {


    let ext_info = format!("inn = {:?}, kpp = {:?}", comp_inn, kpp);
    
    let client = state.config.get_inst_client();

    let header = state.config.get_dadata_header();
    let url =  &state.config.dadata.dadata_comp_url;

	let interval = Duration::from_millis(100);
	
	let mut redis = state.red_man.clone();

	let script = redis::Script::new(
		r#"
			local t = redis.call('TIME')
			local now = t[1] * 1000000 + t[2]

			local next = tonumber(redis.call('GET', KEYS[1])) or now
			local slot = math.max(now, next)

			redis.call('SET', KEYS[1], slot + tonumber(ARGV[1]))

			return slot - now
		
		"#
	);

	let wait_us: u64 = match script
		.key("dadata:next_slot_us")
		.arg(interval.as_micros() as u64)
		.invoke_async(&mut redis)
		.await 
		{
			Ok(wait_us) => wait_us,
			Err(err) => {
				err.process_err(Status::SystemLogicErr, None);
				return Ok(None);
			}
		};

	if wait_us > 0 {
		tokio::time::sleep(Duration::from_micros(wait_us)).await;
	}

    let response = client
        .post(url)
        .headers(header.clone())
        .json(&serde_json::json!({"query": comp_inn}))
        .send()
        .await
        .map_err(|err| err.process_err(Status::QueryPostRequestErr, None))?;
        

    let status = response.status();

    if !status.is_success() {
        let error_body = response.text().await.unwrap_or_else(|_| "Не удалось прочитать тело ответа".to_string());
        return Err(Status::Tech.process_err(Status::QueryPostRequestErr, Some(&error_body)));
    }

    let raw_body = response
		.text()
		.await
		.map_err(|err| {
			let mes = format!(
				"error = {:?},
				error_display = {},
				is_decode = {},
				is_body = {},
				is_timeout = {},
				is_connect = {},
				Failed to read DaData response body",
				err,
				err,
				err.is_decode(),
				err.is_body(),
				err.is_timeout(),
				err.is_connect(),
			);
			Status::log(LL::Error, &mes);
        	err.process_err(Status::MappingError, Some(&ext_info))
    })?;

    let resp_wrap: DadaRespWrap = serde_json::from_str(&raw_body)
        .map_err(|err| {
            let info = format!("SerdeError: {}; {}", err, ext_info);
            err.process_err(Status::MappingError, Some(&info))
        })?;
	
	if resp_wrap.suggestions.is_empty() {
		Status::log(LL::Debug, &format!("Miss dadata result, comp_inn = {:?}, kpp = {:?}", comp_inn, kpp));
	}
	
    let mut iterator = resp_wrap.suggestions.into_iter();

    let mut main_metadata = match iterator.next() {
        Some(elem) => elem.data
            .ok_or_else(|| 
                Status::Tech.process_err(Status::QueryResponseFormatErr, None))?,
        None => return Ok(None)
    };

    if kpp.is_empty() {
        return Ok(Some(main_metadata));
    }

    if main_metadata.kpp.is_none() {
        main_metadata.kpp = Some(Kpp::new("0")?);
    }
  
    let element = iterator
        .find(|s| {
            s.data.as_ref().and_then(|d| d.kpp.as_ref()) == Some(kpp)
        });
    
    if let Some(branch_elem) = element && let Some(branch_metadata) = branch_elem.data {
		main_metadata.merge_dynamic(branch_metadata);
	}
    
    Ok(Some(main_metadata))
}
