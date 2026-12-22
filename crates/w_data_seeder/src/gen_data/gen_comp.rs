use std::time::Duration;
use std::fs::OpenOptions;
use std::io::Write;

use rand::{Rng, RngExt};
use reqwest::header::{CONTENT_TYPE, ACCEPT, HeaderMap};

use shared_lib::sql_models::company::implements::Company;
use shared_lib::{Status, LL};
use shared_lib::primitives::frozen::text::{CompInn};
use shared_lib::service::api_routes::implements::ApiRoutes;


const CONN_TIME_OUT: Duration = Duration::from_millis(1000);
const TOT_TIME_OUT: Duration = Duration::from_millis(7700);
const REQ_INTERVALS: Duration = Duration::from_millis(500);
const RETRIES: u32 = 1;
const BACK_API_URL: &'static str = "http://127.0.0.1";
const DATA_PATH: &'static str = "/home/khab-rin/dev/fin_app_full/crates/w_data_seeder/data/companys";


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

const FIRST_FOUR: [u32; 36] = [1655, 1657, 1658, 1659, 1660, 1650, 7701, 7702, 7703, 7704, 7705, 7706, 7707, 7708, 7709, 7710, 7714, 7715, 7724, 7728, 7736, 7801, 7802, 7804, 7810, 7813, 7814, 7840, 7841, 7842, 6670, 6671, 5406, 5407, 2310, 2311];

pub async fn gen_companys_dadata(
) -> Result<(), Status> {

	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(DATA_PATH).map_err(|_| Status::Unknown)?;

	let mut inn_data: Vec<CompInn> = vec![];

	let back_api_url = format!("{}/{}",
		BACK_API_URL.trim_end_matches('/'), 
		ApiRoutes::SeederCompanys.get_path().trim_end_matches('/')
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


	for _ in 0..9500 {
		if let Some(i) = generate_valid_comp_inn() {
			inn_data.push(i);
		}

		if inn_data.len() == 30 {
			
			let response = match mid_client
				.post(&back_api_url)
				.headers(back_api_header.clone())
				.json(&inn_data)
				.send()
				.await
			{
				Ok(r) => r,
				Err(_) => {return Err(Status::Unknown);}
			};

			if !response.status().is_success() { return Err(Status::Unknown);}

			let companys: Vec<Company> = match response.json().await {
				Ok(v) => v,
				Err(_) => return Err(Status::Unknown)
			};
			Status::log(LL::Info, &format!("{} new companys were added", companys.len()));

			let json_bytes = serde_json::to_string_pretty(&companys).map_err(|_| Status::Unknown)?;
			writeln!(file, "{}", json_bytes).map_err(|_| Status::Unknown)?;

			
			inn_data = vec![];
		}

		
	}

	Err(Status::Unknown)
}



pub fn generate_valid_comp_inn() -> Option<CompInn> {
    let mut rng = rand::rng(); // в rand 0.8 используй rand::thread_rng()
    let weights: [u32; 9] = [2, 4, 10, 3, 5, 9, 4, 6, 8];

    loop {
        let mut digits = [0u8; 10];

        let ind: usize = rng.random_range(0..=35);
		let mut val = FIRST_FOUR[ind];

		for i in (0..4).rev() {
			digits[i] = (val % 10) as u8;
			val /= 10;
		}

        for i in 4..9 {
            digits[i] = rng.random_range(0..=9);
        }

        let sum: u32 = digits[..9]
            .iter()
            .zip(weights.iter())
            .map(|(&d, &w)| (d as u32) * w)
            .sum();

        digits[9] = ((sum % 11) % 10) as u8;

        let inn_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

        if let Ok(valid_inn) = CompInn::new(&inn_str) {
            return Some(valid_inn);
        }
    }
}