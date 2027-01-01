use std::sync::OnceLock;

use reqwest::header::{HeaderMap, HeaderName, CONTENT_TYPE, ACCEPT, AUTHORIZATION};
use serde::{Deserialize, Serialize};


use shared_lib::{Status, LL};
use shared_lib::service::auth_service::general::*;
use shared_lib::service::auth_service::back_api_state::*;
use shared_lib::make_header;

pub struct BackApiState {
    pub pool_fast: sqlx::PgPool,
    pub pool_long: sqlx::PgPool,
    pub config: &'static Config,
	pub red_man: redis::aio::ConnectionManager,
}

#[derive(Debug)]
pub struct DadataRedis {
	pub time_key: &'static str,
	pub count_key: &'static str,
	pub count_value: i32,
	pub max_time: i32
}

#[derive(Debug)]
pub struct RedisKeys {
	pub dadata: DadataRedis
}

impl Default for RedisKeys {
	fn default() -> Self {
		Self {
			dadata: DadataRedis { 
				time_key: "dadata:t", 
				count_key: "dadata:c", 
				count_value: 9500, 
				max_time: 3000 
			}
		}
	}
}

#[derive(Deserialize, Debug)]
pub struct Config {
    #[serde(skip)]
    pub data_base: DataBase,
	#[serde(skip)]
	pub is_real: bool,

    pub network: NetWork,
    pub postgresql_options: PostgresQlOptions,
    pub dadata: Dadata,
    pub smsru: SmsRu,
    pub email_sender: EmailSender,
	
    #[serde(skip)]
    pub crypto_servise: CryptoService,

    #[serde(skip)]
    pub clients: Clients,
    
    #[serde(skip)]
    pub headers: Headers,

	#[serde(skip)]
	pub redis_keys: RedisKeys,
}

#[derive(Deserialize, Debug)]
pub struct PostgresQlOptions {
    pub fast_max_conn: u32,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub fast_timeout: std::time::Duration,
    pub long_max_conn: u32,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub long_timeout:std::time::Duration
}

#[derive(Deserialize, Debug)]
pub struct NetWork {
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub inst_conn_timeout:std::time::Duration,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub inst_tot_timeout:std::time::Duration,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub inst_request_interval:std::time::Duration,
    pub inst_retries: u32,

    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub std_conn_timeout:std::time::Duration,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub std_tot_timeout:std::time::Duration,
    #[serde(deserialize_with = "time_parser::duration_from_f64")]
    pub std_request_interval:std::time::Duration,
    pub std_retries: u32,
    }

#[derive(Default, Debug)]
pub struct Clients {
    pub instant: OnceLock<reqwest_middleware::ClientWithMiddleware>,
    pub standard: OnceLock<reqwest_middleware::ClientWithMiddleware>,
}

impl Config {
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<Config> = OnceLock::new();
        INSTANCE.get_or_init(|| {
            dotenvy::dotenv().ok();

            let toml_str = include_str!("../config.toml"); 

            let mut config: Config = toml::from_str(toml_str)
                .expect("CONFIG_TOML_PARSE_ERROR!!!");

			config.is_real = std::env::var("IS_REAL")
				.map(|v| v.trim().to_lowercase() != "false")
				.unwrap_or(true);

            config.data_base.database_url = std::env::var("DATABASE_URL")
                .expect("MISSING_ENV_DATABASE_URL!!");

            config.dadata.comp_free_api = std::env::var("DADATA_COMP_FREE_API")
                .expect("MISSING_ENV_DADATA_API_KEY!!!");

            config.dadata.paid_api_key = std::env::var("DADATA_PAID_KEY")
                .expect("MISSING_ENV_DADATA_PAID_KEY");
            
            config.smsru.api = std::env::var("SMSRU_API_KEY")
                .expect("MISS_SMSRU_API_KEY");

            config.email_sender.api = std::env::var("EMAIL_SENDER_API_KEY")
                .expect("MISS_EMAIL_SENDER_API_KEY");

            config.crypto_servise.url = std::env::var("CRYP_SERV_URL")
                .expect("MISS_CRYP_SERV_API_URL");

            let inst_client = make_client(
                config.network.inst_conn_timeout, 
                config.network.inst_tot_timeout, 
                config.network.inst_request_interval, 
                config.network.inst_retries);
            
            config.clients.instant.set(inst_client).expect("STATIC_MEMORY_ERROR!!!");
            
            let std_client = make_client(
                config.network.std_conn_timeout, 
                config.network.std_tot_timeout, 
                config.network.std_request_interval, 
                config.network.std_retries);
            
            config.clients.standard.set(std_client).expect("STATIC_MEMORY_ERROR!!!");
   
            let dadata_header = make_header!([
                CONTENT_TYPE => "application/json",
                ACCEPT => "application/json",
                AUTHORIZATION => format!("Token {}", config.dadata.comp_free_api),
                HeaderName::from_static("x-secret") =>
                    config.dadata.paid_api_key
            ]);

            config.headers.dadata_header.set(dadata_header).expect("STATIC_MEMORY_ERROR!!!");

            config
        })
    }

    pub fn get_inst_client(&self) -> &'static reqwest_middleware::ClientWithMiddleware {
        Self::global().clients.instant.get().expect("STATIC_MEMORY_ERROR!!!")
    }

    pub fn get_std_client(&self) -> &'static reqwest_middleware::ClientWithMiddleware {
        Self::global().clients.standard.get().expect("STATIC_MEMORY_ERROR!!!")
    }

    pub(crate) fn get_dadata_header(&self) -> &'static HeaderMap {
        Self::global().headers.dadata_header.get().expect("STATIC_MEMORY_ERROR!!!")
    }



}


pub(crate) async fn create_pool(base_url: &str, max_conn: &u32, timeout: &std::time::Duration) -> sqlx::PgPool {
    let mut attempts = 0;
    loop {
        attempts += 1;
        let pool_result = sqlx::postgres::PgPoolOptions::new()
            .max_connections(*max_conn)
            .acquire_timeout(*timeout)
            .connect(base_url)
            .await;

        match pool_result {
            Ok(p) => return p,
            Err(er) => {
				Status::log(LL::Warn, &format!("Попытка подключения к БД №{} не удалась, attempts = ", attempts));
                if attempts == 5 {
					Status::log(LL::Warn, "ФАТАЛЬНАЯ ОШИБКА: Не удалось подключиться к PostgreSQL.");
                    panic!("Database connection failed: {}", er);
                }
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
}
