use std::fs;
use std::io::Write;


use rand::RngExt;
use shared_lib::primitives::frozen::text::*;
use shared_lib::primitives::frozen::text_base::*;
use shared_lib::sql_models::person::implements::*;
use shared_lib::primitives::composite::implements::Fio;
use shared_lib::sql_models::id_rules::IdRules;
use shared_lib::service::parsers::dadata::implements::AdrWrap;
use shared_lib::service::mchd::implements::Gender;
use crate::gen_data::random::*;
use shared_lib::Status;


const DATA_PATH: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/person_sintetic";

pub fn gen_persons_sintetic() -> Result<(), Status> {
	let mut file = fs::OpenOptions::new()
		.create(true)
		.append(true)
		.open(DATA_PATH)
		.map_err(|_| {
			eprint!("FILE OPEN ERROR, FILE = gen_persons, field = 23");
			Status::FileCreateError
		})?;

	for i in 0..10000 {

		let pers_inn = gen_ran_pers_inn();
		let snils = gen_ran_snils();

		let rules = IdRules::Person { pers_inn: pers_inn.clone(), snils: snils.clone() };
		let pers_id = rules.make_stat_id();
		let g = if i % 2 == 0 { Gender::Male } else { Gender::Female };

		let mut phone: std::collections::HashSet<Phone> = std::collections::HashSet::new();
		phone.insert(gen_rand_phone());

		let mut email: std::collections::HashSet<Email> = std::collections::HashSet::new();
		email.insert(gen_ran_email());

		let metadata = PersonMetadata { 
			snils, 
			fio: Fio { 
				sur_name: SurName::unchecked(gen_ran_str(8)), 
				first_name: FirstName::unchecked(gen_ran_str(8)), 
				mid_name: Some(MidName::unchecked(gen_ran_str(8))) 
			}, 
			passport: Some(PassportRf {
				doc_code: PasspRfCode::PasspRf,
				doc_ser_num: PasspRfNumber::new(&gen_ran_dig_str(10))?,
				doc_date: None,
				issued_by: Some(String1_4000::unchecked(gen_ran_str(20))),
				issued_code: None,
				exp_date: Some(Date::unchecked(chrono::Local::now().date_naive()))

			}), 
			address: Some(AdrWrap { 
				short_dada_address: Some(gen_ran_str(20).into_boxed_str()), 
				full_dada_address: Some(gen_ran_str(10).into_boxed_str()),  
				address_data: Some(gen_ran_addr_data()) 
			}), 
			gender: Some(g), 
			birth_day: Some(Date::unchecked(chrono::Local::now().date_naive())),
			phone, 
			email 
		};

		let person = Person {
			pers_id,
			pers_inn,
			metadata,
			last_update: DateTime::unchecked(chrono::Utc::now())
		};

		let json = serde_json::to_string(&person)
			.map_err(|err|{
				eprint!("JSON MAPPING ERR, err = {:?}", err);
				Status::MappingError
			})?;

		writeln!(file, "{}", json)
			.map_err(|err| {
				eprintln!("line = {}, {:?}", 86, err);
				Status::MappingError
			})?;

		if i % 100 == 0 {
			eprintln!("{} persons were writed", i);
		}

	}

	Ok(())

}

pub fn gen_ran_person() -> Result<Person, Status> {
	let pers_inn = gen_ran_pers_inn();
	let snils = gen_ran_snils();

	let rules = IdRules::Person { pers_inn: pers_inn.clone(), snils: snils.clone() };
	let pers_id = rules.make_stat_id();

	let mut rng = rand::rng();
	let i = rng.random_range(0..=1);

	let g = if i == 0 { Gender::Male } else { Gender::Female };

	let mut phone: std::collections::HashSet<Phone> = std::collections::HashSet::new();
	phone.insert(gen_rand_phone());

	let mut email: std::collections::HashSet<Email> = std::collections::HashSet::new();
	email.insert(gen_ran_email());

	let metadata = PersonMetadata { 
		snils, 
		fio: Fio { 
			sur_name: SurName::unchecked(gen_ran_str(8)), 
			first_name: FirstName::unchecked(gen_ran_str(8)), 
			mid_name: Some(MidName::unchecked(gen_ran_str(8))) 
		}, 
		passport: Some(PassportRf {
			doc_code: PasspRfCode::PasspRf,
			doc_ser_num: PasspRfNumber::new(&gen_ran_dig_str(10))?,
			doc_date: None,
			issued_by: Some(String1_4000::unchecked(gen_ran_str(20))),
			issued_code: None,
			exp_date: Some(Date::unchecked(chrono::Local::now().date_naive()))

		}), 
		address: Some(AdrWrap { 
			short_dada_address: Some(gen_ran_str(20).into_boxed_str()), 
			full_dada_address: Some(gen_ran_str(10).into_boxed_str()),  
			address_data: Some(gen_ran_addr_data()) 
		}), 
		gender: Some(g), 
		birth_day: Some(Date::unchecked(chrono::Local::now().date_naive())),
		phone, 
		email 
	};

	Ok(Person {
		pers_id,
		pers_inn,
		metadata,
		last_update: DateTime::unchecked(chrono::Utc::now())
	})
}