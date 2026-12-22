use shared_lib::service::auth_service::implements::RegInitData;
use shared_lib::primitives::frozen::text::{SurName, FirstName, MidName, PersInn, Snils, Kpp, Phone, Email, Password, BoxUuid };



pub fn gen_auth_json(elem: RegInitData) {
	let RegInitData { 
		sur_name, 
		first_name, 
		mid_name, 
		pers_inn, 
		snils, 
		comp_inn, 
		kpp, 
		phone, 
		email, 
		password, 
		device_id 
	} = elem;

	
}