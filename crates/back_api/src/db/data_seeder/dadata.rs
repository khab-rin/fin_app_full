use tokio::time::Duration;

use shared_lib::sql_models::id_rules::IdRules;
use shared_lib::{Status, ProcessError, LL};
use shared_lib::sql_models::company::implements::{Company};
use shared_lib::service::parsers::dadata::implements::{CtrprtyMetadata, DadaRespWrap};
use shared_lib::primitives::frozen::text::{CompInn, CompType, Date, DateTime};

use crate::config::{BackApiState, DadataRedis};

pub(crate) async fn get_dadata_companys(
    state: &BackApiState,
    comp_inn: &[CompInn],
) -> Result<Vec<Company>, Status> {
	let mut res: Vec<Company> = vec![];

	for c_i in comp_inn {
		let mts_option = get_dadata_mtd(state, c_i).await
			.map_err(|err| err.process_err(err, None))?;
		let mts = mts_option.unwrap_or_default();


		for m in mts {
			let comp_opt = make_company(c_i, m).await
				.map_err(|err| err.process_err(err, None))?;
			if let Some(c) = comp_opt { res.push(c)}
		}
	}

	Status::log(LL::Info, &format!("number of lended companys = {}", res.len()));
	Ok(res)
}


pub async fn get_dadata_mtd(
	state: &BackApiState,
	comp_inn: &CompInn
) -> Result<Option<Vec<CtrprtyMetadata>>, Status> {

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
		Status::log(LL::Info, "Dadata daily limit is full");
		return Ok(None);
	}

	if wait_us > 0 {
		tokio::time::sleep(Duration::from_millis(wait_us as u64)).await;
	}

	let client = state.config.get_inst_client();
	let header = state.config.get_dadata_header();
	let url = &state.config.dadata.dadata_comp_url;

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
        	err.process_err(Status::MappingError, None)
    })?;

    let resp_wrap: DadaRespWrap = serde_json::from_str(&raw_body)
        .map_err(|err| {
            let info = format!("SerdeError: {}", err);
            err.process_err(Status::MappingError, Some(&info))
        })?;
	
	if resp_wrap.suggestions.is_empty() {
		Status::log(LL::Debug, &format!("Miss dadata result, comp_inn = {:?}", comp_inn));
	}
	
    let mut iterator = resp_wrap.suggestions.into_iter();

	let main_metadata = match iterator.next() {
        Some(elem) => elem.data
            .ok_or_else(|| 
                Status::Tech.process_err(Status::QueryResponseFormatErr, None))?,
        None => return Ok(None)
    };

	let mut res: Vec<CtrprtyMetadata> = vec![main_metadata.clone()];

	for elem in iterator {
		if let Some(filial) = elem.data {
			let mut next_mt = main_metadata.clone();
			next_mt.merge_dynamic(filial);
			res.push(next_mt);
		}		
	}

	Status::log(LL::Info, &format!("number of lended companys from dadata get mt funct = {}", res.len()));

	Ok(Some(res))
}

pub async fn make_company(
	comp_inn: &CompInn,
	mut mt: CtrprtyMetadata
) -> Result<Option<Company>, Status> {


	
	let ext_info = format!("METADATA PARSE FAILED, inn = {:?}", comp_inn);

	let kpp = if let Some(k) = &mt.kpp {
		k.clone()
	} else {
		Status::log(LL::Info, &ext_info);
		return Ok(None);
	};

	let okved = match &mt.okved {
        Some(o_d) => {
			Status::log(LL::Info, "OKVED CONTAINED");
			o_d
		},
        None => {
			Status::log(LL::Info, "OKVED MISSED");
			"72.19"   
        }
    };

	let opf_data = match &mt.opf {
        Some(o_d) => o_d,
        None => {
            Status::Tech.process_err(Status::MappingError, Some(&ext_info));
            return Ok(None);
        }
    };

	let opf_code = match &opf_data.opf_code {
        Some(code) => code,
        None => {
            Status::Tech.process_err(Status::MappingError, Some(&ext_info));
            return Ok(None);
        }
    };

	let comp_type = if okved.starts_with("64.1") || okved.starts_with("64.92") {
		CompType::Bank
	} else if opf_code.starts_with('7')
		|| opf_code.starts_with('6')
		|| opf_code.as_ref() == "81"
		|| okved.starts_with("84.")
		|| okved.starts_with("75.")
	{
		CompType::Gov
	} else if opf_code.starts_with('5') {
		CompType::Ip
	} else {
		CompType::ComEnt
	};

	let is_active_data = match &mt.is_active {
        Some(d) => d,
        None => {
            Status::Tech.process_err(Status::MappingError, Some(&ext_info));
            return Ok(None);
        }
    };

    let comp_state = match &is_active_data.status {
        Some(s) => s,
        None => {
            Status::Tech.process_err(Status::MappingError, Some(&ext_info));
            return Ok(None);
        }
    };

    if let Some(ms) = mt.ogrn_date_dadata && let Some(dt) = chrono::DateTime::from_timestamp_millis(ms) {
		let date_str = dt.naive_utc().date().to_string();
		mt.ogrn_date_date = match Date::new(date_str.as_str()) {
			Ok(d) => Some(d),
			Err(err) => {
				err.process_err(Status::MappingError, Some(&ext_info));
				return Ok(None);
			}
		}

    }

	let rule = IdRules::Company { comp_inn: comp_inn.clone(), kpp: kpp.clone() };
	let comp_id = rule.make_stat_id();

	Status::log(LL::Info, "COMPANY SUCCESFULLY FAUNDED");

    Ok(Some(Company {
        comp_id,
        comp_inn: comp_inn.clone(),
        kpp,
        comp_type,  
        comp_status:comp_state.clone(),
        metadata: mt,
        last_update: DateTime::unchecked(chrono::Utc::now())
    }))

}


