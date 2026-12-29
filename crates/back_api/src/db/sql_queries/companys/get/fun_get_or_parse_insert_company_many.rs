use futures::future::try_join_all;

use shared_lib::{Status, ProcessError};
use shared_lib::primitives::frozen::text::BoxUuid;
use shared_lib::sql_models::company::implements::{CompCrateData, Company};
use shared_lib::sql_models::id_rules::IdRules;

use crate::config::BackApiState;

use crate::db::sql_queries::companys::get::que::sql_get_company_option_by_id_function;
use crate::db::sql_queries::companys::add::que::sql_insert_update_company_function;
use crate::db::parsers::dadata::get_new_company::get_dadata_company;
use crate::db::sql_queries::companys::get::que_redis::{get_redis_companys, set_redis_companys, };

pub async fn get_or_parse_insert_company_many_function(
	state: &BackApiState,
	data: Vec<CompCrateData>
) -> Result<Vec<Company>, Status> {

	let n = data.len();

	let ids: Vec<BoxUuid> = data.iter().map(|x| {
		let rule = IdRules::Company { comp_inn: x.comp_inn.clone(), kpp: x.kpp.clone() };
		rule.make_stat_id()
	}).collect();

	let redis_companys: Vec<Option<Company>> = get_redis_companys(state, &ids).await.map_err(|err| err.process_err(err, None))?;

	let mut server_companys: Vec<Option<Company>> = vec![None; n];
	let mut conn = state.pool_fast.acquire().await
		.map_err(|err| err.process_err(Status::SqlPoolErr, None))?;

	for (i, id) in ids.iter().enumerate() {
		if redis_companys[i].is_some() { continue;}
		server_companys[i] = sql_get_company_option_by_id_function(&mut *conn, id).await.map_err(|err| err.process_err(err, None))?;
	}

	drop(conn);

	let mut dadata_companys: Vec<Option<Company>> = vec![None; n];
	let mut dadata_tasks = Vec::with_capacity(n);

	for (i, p) in data.iter().enumerate() {
		if redis_companys[i].is_some() || server_companys[i].is_some() { continue; }
		let c_i = &p.comp_inn;
		let kp = &p.kpp;

		let f = async move {
			let dadata_comp = get_dadata_company(state, c_i, kp).await.map_err(|err| err.process_err(err, None))?;
			Ok::<_, Status>((i, dadata_comp))
		};
		dadata_tasks.push(f);
	}

	for (i, c) in try_join_all(dadata_tasks).await? {
		dadata_companys[i] = c;
	}

	let mut tx = state.pool_fast.begin().await.map_err(|err| {
		let info = &format!("sqlx_err = {:?}", err);
		err.process_err(Status::SqlPoolErr, Some(info.as_str()))
	})?;

	for c in dadata_companys.iter().flatten() {
		sql_insert_update_company_function(&mut *tx, c).await.map_err(|err| err.process_err(err, None))?;
	}

	tx.commit().await.map_err(|err| {
		let info = &format!("sqlx_err = {:?}", err);
		err.process_err(Status::SqlPoolErr, Some(info.as_str()))
	})?;

	let mut redis_set_companys: Vec<&Company> = vec![];
	for i in 0..n {
		if let Some(c) = &server_companys[i] {
			redis_set_companys.push(c);
		} else if let Some(c) = &dadata_companys[i] {
			redis_set_companys.push(c);
		}
	}

	set_redis_companys(state, &redis_set_companys).await.map_err(|err| err.process_err(err, None))?;

	let mut res: Vec<Company> = Vec::with_capacity(n);
	res.extend(redis_companys.into_iter().flatten());
	res.extend(server_companys.into_iter().flatten());
	res.extend(dadata_companys.into_iter().flatten());

	Ok(res)
}