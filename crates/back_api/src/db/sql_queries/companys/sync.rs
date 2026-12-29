use shared_lib::{ProcessError, Status, LL};
use shared_lib::service::database::service::{DatabaseStep, DatabaseInfo};
use shared_lib::sql_models::company::implements::Company;


use crate::config::BackApiState;
use crate::db::sql_queries::companys::get::que::{sql_get_company_option_by_id_function};
use crate::db::sql_queries::companys::add::que::sql_insert_update_company_function;
use crate::db::parsers::dadata::get_new_company::get_dadata_company;
use crate::db::sql_queries::companys::get::que_redis::set_redis_companys;

pub async fn sql_company_sync(
	state: &BackApiState,
	load: &DatabaseStep
) -> Result<DatabaseStep, Status> {

	let failed_result = DatabaseStep::TryLater { text: DatabaseInfo::BackApiError };
	
	let local_companys = match load {
		DatabaseStep::SyncCompanysToServer {companys,} => {
			companys
		},
		_ => {
			Status::Tech.process_err(Status::SystemLogicErr, None);
			return Ok(failed_result);
		}
	};

	let n = local_companys.len();

	let mut del_companys: Vec<Company> = Vec::with_capacity(n);
	let mut server_companys: Vec<Option<Company>> = vec![None; n];

	let mut conn = match state.pool_fast.acquire().await {
		Ok(t) => t,
		Err(err) => {
			err.process_err(Status::SqlPoolErr, None);
			return Ok(failed_result);
		}
	};

	for (i, loc) in local_companys.iter().enumerate() {
		let id = &loc.comp_id;
		let serv = match sql_get_company_option_by_id_function(&mut *conn, id).await {
			Ok(o) =>  o,
			Err(_) => {
				Status::log(LL::Error, "");
				return Ok(failed_result);
			}
		};
		server_companys[i] = serv;
	}

	drop(conn);

	let mut dadata_companys: Vec<Option<Company>> = vec![None; n];
	let mut dadata_tasks = vec![];

	for i in 0..n {
		if server_companys[i].is_some() {continue;}
		let c_i = &local_companys[i].comp_inn;
		let kp = &local_companys[i].kpp;
		let f = async move {
			let da_comp = get_dadata_company(state, c_i, kp).await.map_err(|err| err.process_err(err, None))?;
			Ok::<_, Status>((i, da_comp))
		};
		dadata_tasks.push(f);
	}

	let dadata_res = match futures::future::try_join_all(dadata_tasks).await {
		Ok(r) => r,
		Err(err) => {
			err.process_err(err, None);
			return Ok(failed_result);
		}
	};

	for (i, c) in dadata_res {
		dadata_companys[i] = c;
	}

	let mut updated_companys: Vec<Company> = Vec::with_capacity(n);

	for ((serv_c, da_c), loc) in server_companys.into_iter().zip(dadata_companys).zip(local_companys) {
		if let Some(mut serv) = serv_c {
			serv.merge_acc(loc);
			updated_companys.push(serv);
		} else if let Some(mut da) = da_c {
			da.merge_acc(loc);
			updated_companys.push(da);
		} else {
			del_companys.push(loc.clone())
		}
	}

	let mut tx = match state.pool_fast.begin().await {
		Ok(t) => t,
		Err(err) => {
			Status::log(LL::Error, &format!("{:?}", err));
			return Ok(failed_result);
		}
	};

	for comp in &updated_companys {
		if sql_insert_update_company_function(&mut *tx, comp).await.is_err() {
			Status::log(LL::Error, "");
			return Ok(failed_result);
		}
	}

	if let Err(err) = tx.commit().await {
		let info = format!("{:?}", err);
		err.process_err(Status::SqlCommitErr, Some(&info));
		return Ok(failed_result);
	}

	if let Err(err) = set_redis_companys(state, &updated_companys).await {
		err.process_err(err, None);
	}

	Ok(DatabaseStep::SyncCompanysToClient { del_companys, server_companys: updated_companys })

}