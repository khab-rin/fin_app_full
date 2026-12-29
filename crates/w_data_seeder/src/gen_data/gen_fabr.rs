use std::io::{BufRead};

use std::sync::Arc;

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
use tokio::io::AsyncWriteExt;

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


#[derive(Clone)]
pub struct Writers {
	person: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	pers_ids: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	user: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	user_ids: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	contr: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	contr_ids: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	oper: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
	oper_ids: Arc<tokio::sync::Mutex<tokio::io::BufWriter<tokio::fs::File>>>,
}

#[derive(Clone)]
pub struct Counter {
	person: Arc<tokio::sync::Mutex<(i32, i32)>>,
	user: Arc<tokio::sync::Mutex<(i32, i32)>>,
	contr: Arc<tokio::sync::Mutex<(i32, i32)>>,
	oper: Arc<tokio::sync::Mutex<(i32, i32)>>,
}


pub async fn async_gen_data(
	i: usize,
	comp_ids: Arc<Vec<BoxUuid>>,
	writers: Writers,
	counter: Counter
) -> Result<(), Status> {
	let comp_id = &comp_ids[i];
	let mut rng = rand::make_rng::<rand::rngs::StdRng>();
	let n = comp_ids.len();

	let mut ctrpty_ids: Vec<&BoxUuid> = vec![];
	for _ in 0..10 {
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
		contr_ids.push(contr_id);
		contracts.push(contract);
	}


	let mut persons_buf: Vec<u8> = Vec::new();
	for p in &persons {
		serde_json::to_writer(&mut persons_buf, p).map_err(|_:serde_json::Error| {
			eprintln!("{}", std::panic::Location::caller().line());
			Status::SerializationError
		})?;
		persons_buf.push(b'\n');
	}

	let mut pers_id_buf: Vec<u8> = Vec::new();
	for p_id in &pers_ids {
		serde_json::to_writer(&mut pers_id_buf, p_id)
			.map_err(|_| {
				eprintln!("{}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		pers_id_buf.push(b'\n');
	}

	let mut contr_buf: Vec<u8> = Vec::new();
	for c in &contracts {
		serde_json::to_writer(&mut contr_buf, c)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		contr_buf.push(b'\n');
	}

	let mut contr_ids_buf: Vec<u8> = Vec::new();
	for c_id in &contr_ids {
		serde_json::to_writer(&mut contr_ids_buf, c_id)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		contr_ids_buf.push(b'\n');
	}

	let mut oper_buf: Vec<u8> = Vec::new();
	for o in &operations {
		serde_json::to_writer(&mut oper_buf, o)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		oper_buf.push(b'\n');
	}

	let mut oper_ids_buf: Vec<u8> = Vec::new();
	for o_id in &oper_ids {
		serde_json::to_writer(&mut oper_ids_buf, o_id)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		oper_ids_buf.push(b'\n');
	}

	let mut user_buf: Vec<u8> = Vec::new();
	for user in &users {
		serde_json::to_writer(&mut user_buf, user)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		user_buf.push(b'\n');
	}

	let mut user_ids_buf: Vec<u8> = Vec::new();
	for u_id in &user_ids {
		serde_json::to_writer(&mut user_ids_buf, u_id)
			.map_err(|_| {
				eprintln!("line = {}", std::panic::Location::caller().line());
				Status::SerializationError
			})?;
		user_ids_buf.push(b'\n');
	}

	let person_block = async {
		let count: Option<i32> = {
			let mut guard = counter.person.lock().await;
			guard.0 += persons.len() as i32;
			if guard.0 - guard.1 >= 10000 {
				guard.1 = guard.0;
				Some(guard.0)
			} else {
				None
			}
		};

		let mut writer = writers.person.lock().await;
		writer.write_all(&persons_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;

		if let Some(c) = count {
			eprintln!("totally {} persons were added", c);
		}
		Ok::<(), Status>(())
	};

	let person_ids_block = async {
		let mut writer = writers.pers_ids.lock().await;
		writer.write_all(&pers_id_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		Ok::<(), Status>(())
	};

	let contr_block = async {
		let count: Option<i32> = {
			let mut guard = counter.contr.lock().await;
			guard.0 += contracts.len() as i32;
			if guard.0 - guard.1 >= 10000 {
				guard.1 = guard.0;
				Some(guard.0)
			} else {
				None
			}
		};

		let mut writer = writers.contr.lock().await;
		writer.write_all(&contr_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		if let Some(c) = count {
			eprintln!("totally {} contracts were added", c);
		}
		Ok::<(), Status>(())
	};

	let contr_id_block = async {
		let mut writer = writers.contr_ids.lock().await;
		writer.write_all(&contr_ids_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		Ok::<(), Status>(())
	};

	let oper_block = async {
		let count: Option<i32> = {
			let mut guard = counter.oper.lock().await;
			guard.0 += operations.len() as i32;
			if guard.0 - guard.1 >= 10000 {
				guard.1 = guard.0;
				Some(guard.0)
			} else {
				None
			}
		};

		let mut writer = writers.oper.lock().await;
		writer.write_all(&oper_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		if let Some(c) = count {
			eprintln!("totally {} operations were added", c);
		}
		Ok::<(), Status>(())
	};

	let oper_id_block = async {
		let mut writer = writers.oper_ids.lock().await;
		writer.write_all(&oper_ids_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		Ok::<(), Status>(())
	};

	let user_block = async {
		let count: Option<i32> = {
			let mut guard = counter.user.lock().await;
			guard.0 += users.len() as i32;
			if guard.0 - guard.1 >= 10000 {
				guard.1 = guard.0;
				Some(guard.0)
			} else {
				None
			}
		};
		let mut writer = writers.user.lock().await;
		writer.write_all(&user_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		if let Some(c) = count {
			eprintln!("totally {} users were added", c);
		}
		Ok::<(), Status>(())
	};

	let user_id_block = async {
		let mut writer = writers.user_ids.lock().await;
		writer.write_all(&user_ids_buf).await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::FileWriteError
		})?;
		Ok::<(), Status>(())
	};

	let _ = tokio::try_join!(
		person_block,
		person_ids_block,
		contr_block,
		contr_id_block,
		oper_block,
		oper_id_block,
		user_block,
		user_id_block
	)?;

	Ok(())
}


pub async fn ran_fabrice() -> Result<(), Status> {
	let comp_ids_file = std::fs::OpenOptions::new()
		.create(false)
		.append(false)
		.read(true)
		.open(COMP_IDS_DATA)
		.map_err(|_| {
			eprintln!("abc");
			Status::FileReadError
		})?;
	
	let reader = std::io::BufReader::new(comp_ids_file);

	let mut comp_ids: Vec<BoxUuid> = vec![];

	for b in reader.lines() {
		let line = b.map_err(|err|{
			eprintln!("err = {:?}, line = {}", err, std::panic::Location::caller().line());
			Status::FileReadError
		})?;
		let trimmed = line.trim();
		if trimmed.is_empty() { continue; }
		let comp_id = BoxUuid::new(&trimmed).map_err(|err| {
			eprintln!("str = {:?}, line = {}", trimmed, std::panic::Location::caller().line());
			err
		})?;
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
		.open(PERS_IDS_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let user_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(USER_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let user_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(USER_IDS_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let contr_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(CONTR_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let contr_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(CONTR_IDS_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let oper_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(OPER_SINT_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;

	let oper_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(OPER_IDS_DATA)
		.await
		.map_err(|_| {eprintln!("asdf");Status::FileReadError})?;


	let pers_wr = tokio::io::BufWriter::new(person_file);
	let pers_ids_wr = tokio::io::BufWriter::new(person_ids_file);
	let user_wr = tokio::io::BufWriter::new(user_file);
	let user_ids_wr = tokio::io::BufWriter::new(user_ids_file);
	let cont_wr = tokio::io::BufWriter::new(contr_file);
	let contr_ids_wr = tokio::io::BufWriter::new(contr_ids_file);
	let oper_wr= tokio::io::BufWriter::new(oper_file);
	let oper_ids_wr = tokio::io::BufWriter::new(oper_ids_file);

	let writers = Writers {
		person: Arc::new(tokio::sync::Mutex::new(pers_wr)),
		pers_ids: Arc::new(tokio::sync::Mutex::new(pers_ids_wr)),
		user: Arc::new(tokio::sync::Mutex::new(user_wr)),
		user_ids: Arc::new(tokio::sync::Mutex::new(user_ids_wr)),
		contr: Arc::new(tokio::sync::Mutex::new(cont_wr)),
		contr_ids: Arc::new(tokio::sync::Mutex::new(contr_ids_wr)),
		oper: Arc::new(tokio::sync::Mutex::new(oper_wr)),
		oper_ids: Arc::new(tokio::sync::Mutex::new(oper_ids_wr)),
	};

	let counter = Counter {
		person: Arc::new(tokio::sync::Mutex::new((0, 0))),
		contr: Arc::new(tokio::sync::Mutex::new((0, 0))),
		oper: Arc::new(tokio::sync::Mutex::new((0, 0))),
		user: Arc::new(tokio::sync::Mutex::new((0, 0))),
	};

	let comp_ids_arc = Arc::new(comp_ids);

	let mut handles = Vec::with_capacity(n);

	for i in 0..n {
		let comp_ids_clone = comp_ids_arc.clone();
		let writers_clone = writers.clone();
		let counter_clone = counter.clone();

		let handle = tokio::spawn(async move {
			async_gen_data(
				i, 
				comp_ids_clone, 
				writers_clone, 
				counter_clone
			).await
		});
		handles.push(handle);
	}

	for handle in handles {
		handle.await.map_err(|_| {
			eprintln!("line = {}", std::panic::Location::caller().line());
			Status::Unknown
		})??;
	}

	writers.person.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.pers_ids.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.user.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.user_ids.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.contr.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.contr_ids.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.oper.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;
	writers.oper_ids.lock().await.flush().await.map_err(|_| Status::FileWriteError)?;



	Ok(())
}