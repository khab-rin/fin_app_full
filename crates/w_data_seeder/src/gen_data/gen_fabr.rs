use std::io::BufRead;

use rand::{RngExt};
use chrono::Duration;
use rust_decimal::prelude::ToPrimitive;

use shared_lib::Status;
use shared_lib::primitives::frozen::text::*;
use shared_lib::primitives::frozen::text::RubF;
use shared_lib::sql_models::contracts::implements::Contract;
use shared_lib::sql_models::id_rules::IdRules;
use shared_lib::sql_models::operation::implements::*;
use shared_lib::sql_models::operation::account::Account;
use shared_lib::static_data::null_elems::NULLS;
use shared_lib::sql_models::user::implements::User;
use shared_lib::sql_models::person::implements::Person;

use crate::gen_data::gen_persons::gen_ran_person;
use crate::gen_data::random::*;
use crate::gen_data::gen_comp::{
	COMP_IDS_DATA, PERS_SINT_DATA, PERS_IDS_DATA, USER_SINT_DATA, 
	USER_IDS_DATA, CONTR_SINT_DATA, CONTR_IDS_DATA, OPER_SINT_DATA, OPER_IDS_DATA
};

pub async fn gen_rand_contr(
	comp_id: &BoxUuid, 
	ctrpty_id: &BoxUuid,
	user_id: &BoxUuid
) -> Result<Contract, Status> {

	let mut rng = rand::rng();

	let contract_num = DocNum::new(&gen_ran_str(10))?;
	let contract_date = Date::unchecked(chrono::Utc::now().naive_local());

	let rule = IdRules::Contract { 
		comp_id: comp_id.clone(), 
		ctrpty_id: ctrpty_id.clone(), 
		contract_num: contract_num.clone(), 
		contract_date: contract_date.clone() 
	};

	let contract_id = rule.make_stat_id();

	let tod = chrono::Utc::now().naive_local();
	let st_date = tod - Duration::days(rng.random_range(0..500));
	let end_date = st_date + Duration::days(rng.random_range(100..1000));
	let entr_date = st_date - Duration::days(rng.random_range(0..30));
	let is_active = end_date < tod;
	let is_del = rng.random_range(0..=100) > 95;

	Ok (Contract { 
		contract_id, 
		user_id: user_id.clone(), 
		comp_id: comp_id.clone(), 
		ctrpty_id: ctrpty_id.clone(), 
		contract_num, 
		contract_date, 
		title: gen_ran_str(10).to_string(), 
		st_date: Date::unchecked(st_date), 
		end_date: Date::unchecked(end_date), 
		currency: Currency::RUB, 
		total_amount: RubF::new(&rng.random_range(100..=1000000).to_string())?, 
		payment_deferral_days: Integ::new(&rng.random_range(10..=100).to_string())?, 
		is_active, 
		descrip: gen_ran_str(10).to_string(), 
		entr_date: Date::unchecked(entr_date),  
		is_del 
	})
}




pub async fn gen_rand_operation(
	user_id: &BoxUuid,
	comp_id: &BoxUuid,
	ctrpty_id: Option<&BoxUuid>,
	contract: Option<&Contract>
) -> Result<Operation, Status> {

	let mut rng = rand::rng();

	let is_in_oper = rng.random_range(0..=1) == 0;
	let rand_usize = rng.random_range(0..30) as usize;

	let (debet, credit): (Account, Account) = if ctrpty_id.is_some() {
		if is_in_oper { (Account::BankAcc, Account::Customers) }
		else { (Account::Vendors, Account::BankAcc)}
	} else {
		let d = gen_ran_acc();
		let cor = d.get_correspondents();
		let i = rand_usize % cor.len();
		let c = cor[i].clone();
		(d, c)
	};

	let ctrpty_id = if let Some(id) = ctrpty_id {
		id.clone()
	} else {
		comp_id.clone()
	};

	let (oper_date, doc_date, entr_date, amount): (Date, Date, Date, RubF) = if let Some(con) = contract {
		let st_date: chrono::NaiveDate = *con.st_date.as_ref();
		let end_date: chrono::NaiveDate = *con.end_date.as_ref();
		let cont_rub_f = con.total_amount.clone();

		let cont_rub_ind: i32 = (cont_rub_f.to_f32().unwrap_or(0.0) as i32).max(1000);
		let rand_rub = rng.random_range(1000..=cont_rub_ind).to_string();
		let rub_f = RubF::new(&rand_rub)?;

		let days_diff = end_date.signed_duration_since(st_date).num_days();
		let random_date: chrono::NaiveDate = if days_diff > 0 {
			let offset = rng.random_range(0..=days_diff);
			st_date + Duration::days(offset)
		} else {
			st_date
		};

		let doc_offset = Duration::days(rng.random_range(0..=20));
		let raw_doc_date = (random_date - doc_offset).max(st_date);

		let entr_offset = Duration::days(rng.random_range(0..=100));
		let raw_entr_date = random_date + entr_offset;

		(
			Date::unchecked(random_date),
			Date::unchecked(raw_doc_date),
			Date::unchecked(raw_entr_date),
			rub_f,
		)
	} else {
		let tod = chrono::Utc::now().date_naive();
		let diff = Duration::days(rng.random_range(0..1000));
		let op_d = tod - diff;

		let doc_offset = Duration::days(rng.random_range(0..=20));
		let doc_d = op_d - doc_offset;

		let entr_offset = Duration::days(rng.random_range(0..=100));
		let entr_d = (op_d + entr_offset).min(tod);

		let rub_str = rng.random_range(1000..100000).to_string();
		let rub_f = RubF::new(&rub_str)?;

		(
			Date::unchecked(op_d),
			Date::unchecked(doc_d),
			Date::unchecked(entr_d),
			rub_f,
		)
	};

	let doc_num = DocNum::new(&gen_ran_str(10))?;


	let rule = IdRules::Operation { 
		comp_id: Some(comp_id.clone()), 
		ctrpty_id: Some(ctrpty_id.clone()), 
		debet: Some(debet.clone()), 
		credit: Some(credit.clone()), 
		oper_date: Some(oper_date.clone()), 
		amount: Some(amount.clone()), 
		doc_num: Some(doc_num.clone()) 
	};

	let oper_id = rule.make_stat_id();

	let contract_id = if let Some(c) = contract {
		c.contract_id.clone()
	} else {
		NULLS.id.contract_id.clone()
	};

	let doc_t = rng.random_range(0..=21);
	let doc_type = get_ran_doc_t(rng.random_range(0..=21));

	let is_storno = rng.random_range(0..=100) > 98;
	let is_del: bool = rng.random_range(0..=100) > 95;

	Ok(Operation {
		oper_id,
		user_id: user_id.clone(),
		comp_id: comp_id.clone(),
		ctrpty_id,
		contract_id,
		debet,
		credit,
		amount,
		oper_date,
		doc_type,
		doc_num,
		doc_date,
		is_storno,
		is_del,
		entr_date, 
	})
}


pub async fn gen_ran_user(
	pers_id: &BoxUuid,
	comp_id: &BoxUuid
) -> Result<User, Status> {
	let rule = IdRules::User { 
		comp_id: comp_id.clone(), 
		pers_id: pers_id.clone() 
	};
	let user_id = rule.make_stat_id();

	let guids = vec![BoxUuid::unchecked(uuid::Uuid::new_v4()), BoxUuid::unchecked(uuid::Uuid::new_v4())];
	let last_update = DateTime::unchecked(chrono::Utc::now());

	Ok(User { 
		user_id, 
		guids: guids.into_iter().collect(), 
		powers: std::collections::HashMap::new(), 
		last_update
	})
}



pub async fn ran_fabrice() -> Result<(), Status> {

	let mut rng = rand::rng();

	let comp_ids_file = std::fs::OpenOptions::new()
		.create(false)
		.append(false)
		.read(true)
		.open(COMP_IDS_DATA)
		.map_err(|_| {
			eprintln!("");
			Status::FileReadError
		})?;
	
	let reader = std::io::BufReader::new(comp_ids_file);

	let mut comp_ids: Vec<BoxUuid> = vec![];
	for b in reader.lines().flatten() {
		let comp_id: BoxUuid = serde_json::from_str(&b)
			.map_err(|err| {eprintln!("{:?}, line {}", err, 278); Status::MappingError})?;
		comp_ids.push(comp_id);
	}

	let n = comp_ids.len();
	
	let person_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let person_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let user_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let user_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let contr_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let contr_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let oper_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let oper_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(PERS_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;


	let mut pers_wr = tokio::io::BufWriter::new(person_file);
	let mut pers_ids_wr = tokio::io::BufWriter::new(person_ids_file);
	let mut user_wr = tokio::io::BufWriter::new(user_file);
	let mut user_ids_wr = tokio::io::BufWriter::new(user_ids_file);
	let mut cont_wr = tokio::io::BufWriter::new(contr_file);
	let mut contr_ids_wr = tokio::io::BufWriter::new(contr_ids_file);
	let mut oper_wr= tokio::io::BufWriter::new(oper_file);
	let mut oper_ids_wr = tokio::io::BufWriter::new(oper_ids_file);

	let mut pers_c = 0;
	let mut contr_c = 0;
	let mut users_c = 0;
	let mut oper_c = 0;

	for i in 0..n {
		let comp_id = &comp_ids[i];

		let mut ctrpty_ids: Vec<&BoxUuid> = vec![];
		for _ in 0..5 {
			let ctrpty_ran_n = rng.random_range(0..n);
			ctrpty_ids.push(&comp_ids[ctrpty_ran_n]);
		}

		let mut persons: Vec<Person> = vec![];
		for _ in 0..10 { persons.push(gen_ran_person()?)}
		let pers_ids: Vec<BoxUuid> = persons.iter().map(|x| x.pers_id.clone()).collect();

		let mut users: Vec<User> = vec![];
		let mut user_ids: Vec<BoxUuid> = vec![];
		for pers_id in pers_ids.iter() {
			let user = gen_ran_user(pers_id, comp_id).await?;
			user_ids.push(user.user_id.clone());
			users.push(user);
		}

		let mut contracts: Vec<Contract> = vec![];
		let mut contr_ids: Vec<BoxUuid> = vec![];

		let mut operations: Vec<Operation> = vec![];
		let mut oper_ids: Vec<BoxUuid> = vec![];

		for _ in 0..10 {
			let user_id = &user_ids[rng.random_range(0..10)];
			let ctrpty_id = ctrpty_ids[rng.random_range(0..10)];
			let contract = gen_rand_contr(comp_id, ctrpty_id, user_id).await?;
			let contr_id = contract.contract_id.clone();

			for _ in 0..10 {
				let operation = gen_rand_operation(
					user_id, 
					comp_id, 
					Some(ctrpty_id), 
					Some(&contract)
				).await?;

				oper_ids.push(operation.oper_id.clone());
				operations.push(operation);
			}
		}
		

		
	}



	Ok(())
}