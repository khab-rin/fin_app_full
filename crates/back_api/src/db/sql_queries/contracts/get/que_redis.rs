use std::borrow::Borrow;

use shared_lib::{ProcessError, Status, LL};
use shared_lib::primitives::frozen::text::BoxUuid;
use shared_lib::sql_models::contracts::implements::Contract;
use shared_lib::sql_models::id_rules::RedisKey;

use crate::config::BackApiState;

pub async fn redis_qet_contracts_function<T>(
	state: &BackApiState,
	ids: Vec<T>
) -> Result<Vec<Option<Contract>>, Status> 
where T: Borrow<BoxUuid>
{

	let keys: Vec<String> = ids.iter().map(|x|
		RedisKey::Contract.make_red_key(x.borrow())
	).collect();

	let mut redis = state.red_man.clone();

	let script = redis::Script::new(r#"
		local res = {}
		for i=1, #KEYS do
			local contr = redis.call("GET", KEYS[i])
			if contr == nil then 
				res[i] = false
			else
				res[i] = contr
			end
		end
		return res
	"#);

	let redis_res: Vec<Option<String>> = script
		.key(&keys)
		.invoke_async(&mut redis)
		.await
		.map_err(|err| {
			let info = format!("err = {:?}", err);
			err.process_err(Status::RedisQueryError, Some(&info))
	})?;

	let res: Vec<Option<Contract>> = redis_res.into_iter().map(|c| {
		match c {
			None => None,
			Some(s) => {
				match serde_json::from_str::<Contract>(&s) {
					Ok(contract) => Some(contract),
					Err(err) => {
						Status::log(LL:: Error, &err.to_string());
						None
					}
				}
			},
		}
	}).collect();

	Ok(res)

}