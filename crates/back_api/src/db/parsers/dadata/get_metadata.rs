use tokio::time::Duration;

use shared_lib::{ProcessError, Status, LL};
use shared_lib::primitives::frozen::text::{CompInn, Kpp};
use shared_lib::service::parsers::dadata::implements::*;

use crate::config::{BackApiState, DadataRedis};

pub async fn get_dadata_metadata(
    state: &BackApiState, 
    comp_inn: &CompInn, 
    kpp: &Kpp
) -> Result<Option<CtrprtyMetadata>, Status> {


    let ext_info = format!("inn = {:?}, kpp = {:?}", comp_inn, kpp);
    
    let client = state.config.get_inst_client();

    let header = state.config.get_dadata_header();
    let url =  &state.config.dadata.dadata_comp_url;

	let mut redis = state.red_man.clone();
	let DadataRedis { 
		time_key, 
		count_key, 
		count_value, 
		max_time 
	} = state.config.redis_keys.dadata;

	let script = redis::Script::new(
		r#"
			local c = tonumber(redis.call("GET", KEYS[2])) or 0
			if c > tonumber(ARGV[1]) then return -1 end
			local t = redis.call('TIME')
			local now = t[1] * 1000 + math.floor(t[2] / 1000)
			local prev_call_t = tonumber(redis.call("GET", KEYS[1])) or now - 100
			local next_call_t = math.max(prev_call_t + 100, now)
			local w = next_call_t - now
			if w > tonumber(ARGV[2]) then return -1 end
			if c == 0 then 
				redis.call("SET", KEYS[2], 1, "EX", 86400)
			else
				redis.call("SET", KEYS[2], c + 1, "KEEPTTL")
			end
			redis.call("SET", KEYS[1], next_call_t)
			return w
		"#
	);

	let wait_us: i64 = match script
		.key(time_key)
		.key(count_key)
		.arg(count_value)
		.arg(max_time)
		.invoke_async(&mut redis)
		.await	 
	{
		Ok(w) => w,
		Err(err) => {
			err.process_err(Status::SystemLogicErr, None);
			return Ok(None);
		}	
	};
	
	if wait_us < 0 {
		return Ok(None);
	}

	if wait_us > 0 {
		tokio::time::sleep(Duration::from_millis(wait_us as u64)).await;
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
