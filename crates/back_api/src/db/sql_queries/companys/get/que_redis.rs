use std::borrow::Borrow;

use shared_lib::{Status, LL};
use shared_lib::primitives::frozen::text::BoxUuid;
use shared_lib::sql_models::company::implements::Company;
use shared_lib::sql_models::id_rules::RedisKey;

use crate::config::BackApiState;

pub async fn get_redis_companys<T>(
	state: &BackApiState,
	ids: &[T]
) -> Result<Vec<Option<Company>>, Status> 
where T: Borrow<BoxUuid>,
{
	if ids.is_empty() {
		return Ok(vec![]);
	}
	
	let red_keys: Vec<String> = ids
		.iter()
		.map(|x| RedisKey::Company.make_red_key(x.borrow()))
		.collect();

	let mut redis = state.red_man.clone();

	let script = redis::Script::new(r#"
		local res = {}
		for i=1, #KEYS do
			local t = redis.call("GET", KEYS[i])
			if t then
				redis.call("EXPIRE", KEYS[i], 300)
				res[i] = t
			else
				res[i] = false
			end
		end
		return res
	"#);

	let redis_res: Vec<Option<String>> = match script
		.key(&red_keys)
		.invoke_async(&mut redis)
		.await 
	{
		Ok(r) => r,
		Err(err) =>  {
			Status::log(LL::Error, &format!("redis err = {:?}", err));
			return Ok(vec![None; ids.len()])
		}
	};

	let res: Vec<Option<Company>> = redis_res.into_iter().map(|c| {
		match c {
			None => None,
			Some(s) => {
				match serde_json::from_str::<Company>(&s) {
					Ok(company) => Some(company),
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


pub async fn set_redis_companys<T>(
	state: &BackApiState,
	companys: &[T]
) -> Result<(), Status> 
where T: Borrow<Company>,
{

	let mut redis_keys = Vec::with_capacity(companys.len());
	let mut redis_comp = Vec::with_capacity(companys.len());

	for c in companys {
		let comp = c.borrow();
		match serde_json::to_string(comp) {
			Ok(json) => {
				redis_keys.push(RedisKey::Company.make_red_key(&comp.comp_id));
				redis_comp.push(json);
			}
			Err(err) => {
				Status::log(LL::Error, &format!("json_err = {:?}", err));
			}
		}
	}

	if redis_keys.is_empty() {
		return Ok(());
	}


	let mut redis = state.red_man.clone();

	let script = redis::Script::new(r#"
		for i=1, #KEYS do
			redis.call("SET", KEYS[i], ARGV[i], "EX", 300)
		end
	"#);

	
	if let Err(err) = script
        .key(&redis_keys)
        .arg(&redis_comp)
        .invoke_async::<()>(&mut redis)
        .await
    {
        Status::log(LL::Error, &format!("redis_err = {:?}", err));
    }

	Ok(())

}