use shared_lib::sql_models::id_rules::IdRules;
use shared_lib::{Status, ProcessError};
use shared_lib::sql_models::company::implements::{Company};
use shared_lib::primitives::frozen::text::{CompInn, Kpp};

use crate::config::BackApiState;

use crate::db::parsers::dadata::get_new_company::get_dadata_company;
use crate::db::sql_queries::companys::get::que::sql_get_company_by_inn_kpp_function;
use crate::db::sql_queries::companys::get::que_redis::{get_redis_companys, set_redis_companys};
use crate::db::sql_queries::companys::add::que::sql_insert_update_company_function;

pub async fn get_or_parse_insert_one_company_function(
	state: &BackApiState,
	comp_inn: &CompInn,
	kpp: &Kpp
) -> Result<Option<Company>, Status> {

	let rule = IdRules::Company { comp_inn: comp_inn.clone(), kpp: kpp.clone() };
	let comp_id = rule.make_stat_id();

	let redis_companys = get_redis_companys(state, &[comp_id]).await.map_err(|err| err.process_err(err, None))?;

	if !redis_companys.is_empty() && let Some(c) = &redis_companys[0] {
		return Ok(Some(c.clone()));
	}

	let server_company = sql_get_company_by_inn_kpp_function(
		&state.pool_fast,
		comp_inn,
		kpp
	).await.map_err(|err| err.process_err(err, None))?;

	if let Some(c) = server_company { 
		set_redis_companys(state, &[&c]).await.map_err(|err| err.process_err(err, None))?;
		return Ok(Some(c));
	}

	let dadata_company = get_dadata_company(state, comp_inn, kpp).await
		.map_err(|err| err.process_err(err, None))?;

	if let Some(c) = dadata_company {
		sql_insert_update_company_function(&state.pool_fast, &c).await
			.map_err(|err| err.process_err(err, None))?;
		set_redis_companys(state, &[&c]).await.map_err(|err| err.process_err(err, None))?;
		return Ok(Some(c));
	}

	Ok(None)
}