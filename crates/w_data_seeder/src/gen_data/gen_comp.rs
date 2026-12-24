use std::time::Duration;
use std::fs::OpenOptions;
use std::io::Write;


use reqwest::header::{CONTENT_TYPE, ACCEPT};

use shared_lib::primitives::frozen::text_base::{String1_1000, String3_129};
use shared_lib::service::parsers::dadata::implements::CtrprtyMetadata;
use shared_lib::sql_models::company::implements::Company;
use shared_lib::{ProcessError, Status};
use shared_lib::primitives::frozen::text::{DateTime, BranchType, CompInn, CompStatus, CompType, Kpp, Okpo, OpfCode};
use shared_lib::service::parsers::dadata::implements::*;
use shared_lib::service::api_routes::implements::ApiRoutes;
use shared_lib::sql_models::id_rules::IdRules;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

use crate::gen_data::random::*;


pub const CONN_TIME_OUT: Duration = Duration::from_millis(1000);
pub const TOT_TIME_OUT: Duration = Duration::from_millis(7700);
pub const REQ_INTERVALS: Duration = Duration::from_millis(500);
pub const RETRIES: u32 = 1;
pub const BACK_API_URL: &str = "http://127.0.0.1:3000";
pub const COMP_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/companys";
pub const COMP_SINT_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/companys_sint";
pub const COMP_IDS_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/comp_ids";
pub const PERS_SINT_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/persons";
pub const PERS_IDS_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/pers_ids";
pub const USER_SINT_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/users";
pub const USER_IDS_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/user_ids";
pub const CONTR_SINT_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/contract";
pub const CONTR_IDS_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/contr_ids";
pub const OPER_SINT_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/operations";
pub const OPER_IDS_DATA: &str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/oper_ids";

#[macro_export]
macro_rules! make_header {
    ( [ $($key:expr => $val:expr),* $(,)? ] ) => {
        {
            let mut new_header = reqwest::header::HeaderMap::new();
            $(
                new_header.insert($key,
                    reqwest::header::HeaderValue::from_str(&$val.to_string())
                        .expect("HEADER_VALUE_ERROR!!!")
                );
            )*
            new_header
        }       
    };
}


pub async fn gen_companys_dadata(
) -> Result<(), Status> {

	let mut count = 1;

	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(COMP_DATA).map_err(|err| err.process_err(Status::FileReadError, Some("line 46")))?;

	let mut inn_data: Vec<CompInn> = vec![];

	let back_api_url = format!("{}/{}",
		BACK_API_URL.trim_end_matches('/').trim_start_matches('/'), 
		ApiRoutes::SeederCompanys.get_path().trim_end_matches('/').trim_start_matches('/')
	);

	let back_api_header = make_header!([
		CONTENT_TYPE => "application/json",
		ACCEPT => "application/json"
	]);

	let req_client = reqwest::Client::builder()
		.connect_timeout(CONN_TIME_OUT)
		.timeout(TOT_TIME_OUT)
		.build()
		.expect("msg");

	let retry_policy = reqwest_retry::policies::ExponentialBackoff::builder()
		.jitter(reqwest_retry::Jitter::None)
		.retry_bounds(REQ_INTERVALS, REQ_INTERVALS * 100)
		.base(2)
		.build_with_max_retries(RETRIES);

	let mid_client = reqwest_middleware::ClientBuilder::new(req_client)
		.with(reqwest_retry::RetryTransientMiddleware::new_with_policy(retry_policy))
		.build();
	let mut st_c = 0;

	for _ in 0..90000 {
		inn_data.push(generate_random_comp_inn());

		if inn_data.len() == 30 {
			
			let response = match mid_client
				.post(&back_api_url)
				.headers(back_api_header.clone())
				.json(&inn_data)
				.send()
				.await
			{
				Ok(r) => r,
				Err(err) => {
					eprintln!("line = {}, {:?}", 92, err);
					return Err(Status::ResponseMappingError);}
			};

			if !response.status().is_success() { 
				eprintln!("line = {}", 97);
				return Err(Status::DadataResponseError);}

			let companys: Vec<Company> = match response.json().await {
				Ok(v) => v,
				Err(err) => {
					eprintln!("line = {}, {:?}", 103, err);
					return Err(Status::MappingError)}
			};

			if companys.is_empty() {
				st_c += 1;
			}

			if st_c > 9 { return Ok(());}

			eprintln!("{} were getted from back_api", companys.len());

			for company in companys {
				let json = serde_json::to_string(&company)
					.map_err(|err| {
						eprintln!("line = {}, {:?}", 111, err);
						Status::MappingError
					})?;

				writeln!(file, "{}", json)
					.map_err(|err| {
						eprintln!("line = {}, {:?}", 117, err);
						Status::MappingError
					})?;
				eprintln!("company {} was writed", count);

				count += 1;
				
			}


			inn_data = vec![];
		}
		
	}

	Ok(())
}





pub fn gen_sintetic_companys() -> Result<(), Status> {

	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(COMP_SINT_DATA).map_err(|err| err.process_err(Status::FileReadError, Some("line 46")))?;


	let mut i = 0;

	while i < 10000 {
		let comp_inn = generate_random_comp_inn();
		let kpp: Kpp = generate_random_kpp();

		let comp_type: CompType = generate_comp_type(i);
		let comp_status: CompStatus = generate_comp_status(i);

		let mt = CtrprtyMetadata {
			kpp: Some(kpp.clone()),
			main_manager: Some(MainManager {
				main_manager_fio: Some(gen_ran_str(30).into_boxed_str()),
				manager_title: Some(gen_ran_str(7).into_boxed_str())
			}),
			branch_type: Some(BranchType::new("MAIN")?),
			kind: Some(gen_ran_str(10)),
			is_active: Some(IsCompActive { status: Some(comp_status.clone()), code: Some(gen_ran_str(10)) }),
			opf: Some(OpfData { 
				full_opf: Some(gen_ran_str(7).into_boxed_str()), 
				short_opf: Some(gen_ran_str(7).into_boxed_str()), 
				opf_code: Some(OpfCode::new(gen_ran_opf(i))?) 
			}),
			comp_name: Some(DadaCompName { 
				full_egrul_name: Some(String1_1000::new(&gen_ran_str(15))?), 
				short_egrul_name: Some(String1_1000::new(&gen_ran_str(10))?), 
			}),
			inn: Some(comp_inn.clone()),
			ogrn: Some(gen_ran_ogrn()),
			okpo: Some(gen_ran_okpo()),
			oktmo_company: Some(gen_ran_oktmo()),
			okogu: Some(gen_ran_okogu()),
			okfs: Some(gen_ran_okfs()),
			okved: Some(gen_ran_okved()),
			ogrn_date_dadata: Some(0),
			address: Some(AdrWrap { 
				short_dada_address: Some(gen_ran_str(20).into_boxed_str()), 
				full_dada_address: Some(gen_ran_str(10).into_boxed_str()), 
				address_data: Some(gen_ran_addr_data()) }
			),
			e_mail: Some(String3_129::unchecked(gen_ran_str(10))),
			phone: Some(gen_rand_phone()),
			bank_acc: vec![gen_ran_ras_bic_acc(), gen_ran_ras_bic_acc()],
			ogrn_date_date: None
		};

		let rules = IdRules::Company { comp_inn: comp_inn.clone(), kpp: kpp.clone() };

		let comp_id = rules.make_stat_id();

		let company = Company {
			comp_id,
			comp_inn,
			kpp,
			comp_type,
			comp_status,
			metadata: mt,
			last_update: DateTime::unchecked(chrono::Utc::now())
		};

		let json = serde_json::to_string(&company)
			.map_err(|err| {
				eprintln!("line = {}, {:?}", 111, err);
				Status::MappingError
			})?;

		writeln!(file, "{}", json)
			.map_err(|err| {
				eprintln!("line = {}, {:?}", 117, err);
				Status::MappingError
			})?;
		if i % 100 == 0 {
			eprintln!("{}, company were writed", i);
		}
		
		
		i += 1;
	}

	Ok(())
}

pub async fn extract_comp_ids() -> Result<(), Status> {

	let mut i = 0;

	let comp_file = tokio::fs::OpenOptions::new()
		.create(false)
		.append(false)
		.read(true)
		.open(COMP_SINT_DATA)
		.await
		.map_err(|_| {
			eprintln!("");
			Status::FileReadError
		})?;

	let reader = tokio::io::BufReader::new(comp_file);
	let mut lines = reader.lines();

	let comp_ids_file = tokio::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.read(false)
		.open(COMP_IDS_DATA)
		.await
		.map_err(|_| {
			eprintln!("asdf");
			Status::FileReadError
		})?;
	
	let mut writer = tokio::io::BufWriter::new(comp_ids_file);
	
	while let Some(line) = lines.next_line().await.map_err(|err| {eprintln!("{:?}, line {}", err, 276); Status::FileReadError})? {
		if line.trim().is_empty() { continue; }
		let company: Company = serde_json::from_str(&line).map_err(|err| {eprintln!("{:?}, line {}", err, 278); Status::MappingError})?;
		let out = format!("{}\n", company.comp_id);
		writer.write_all(out.as_bytes()).await.map_err(|err| {eprintln!("{:?}, line {}", err, 280); Status::FileWriteError})?;

		i += 1;
		if i % 100 == 0 {
			eprintln!("{} were executed, id = {:?}", i, company.comp_id);
		}
	};

	writer.flush().await.map_err(|err| {eprintln!("{:?}, line {}", err, 288); Status::FileWriteError})?;

	
	Ok(())
}

