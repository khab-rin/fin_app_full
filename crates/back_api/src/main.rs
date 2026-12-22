mod db;
mod handlers;
mod config;

use std::sync::Arc;
use axum::{routing::post, Router};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use shared_lib::service::api_routes::implements::ApiRoutes;
use shared_lib::static_data::init_re;
use shared_lib::{Status, LL};

use crate::handlers::sql::handlers::sql_new_companys_handler;

use crate::db::sql_queries::null_elems::make_null_postgress_elements;

use crate::handlers::service::auth_service::handler::{
    register_step1_handler, 
    register_step2_handler, 
    make_session_by_tell_call_handler, 
    restore_by_password_handler, 
    restore_by_token_handler
};

use crate::handlers::service::mchd::handler::{
	verify_user_power_exist_handler,
    register_mchd_hadler,
    show_powers_handler
};

use crate::handlers::service::seeder::handlers::{
	seeder_gen_companys_handler
};

use crate::handlers::sql::handlers::{
    get_person_by_inn_handler,
    sql_add_new_contract_handler,
	sql_operations_add_many_handler,
	sql_sync_handler,
	get_or_parse_insert_company_many_handler,
	get_or_parse_insert_company_one_handler,
};


#[tokio::main]
async fn main() {

    // 1. Создаем логгер в файл
    // 1.1 создаватель ежедневных файлов
    let file_appender = tracing_appender::rolling::daily("logs", "back_api.log");

    // 1.2 делаем асинхронный записыватель
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    // 2. Делаем форматтер для консоли (райтер, цветной, имя файла, строки, модуля)
    let console_formatter = fmt::layer()
        .with_writer(std::io::stdout)
        .pretty()
        .with_ansi(true)
        .with_file(false)
        .with_line_number(false)
        .with_target(false);

    // 3. Делаем черно белый форматтер для записи в файл (райтер, чб, имя файла, строки, модуля)
    let file_formatter = fmt::layer()
        .with_writer(non_blocking)
        .pretty()
        .with_ansi(false)
        .with_file(false)
        .with_line_number(false)
        .with_target(false);

    // 4. Задаем фильтры для консоли и записи в файл с помощью строки
    let log_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "back_api=trace,shared_lib=trace,tower_http=warn,axum=warn,sqlx=warn".into());

    // 5. Регистрируем все вместе
    tracing_subscriber::registry()
        .with(log_filter)
        .with(console_formatter)
        .with(file_formatter)
        .init();

    init_re();

    let base_url = &config::Config::global().data_base.database_url;

    let pool_fast = config::create_pool(
        base_url, 
        &config::Config::global().postgresql_options.fast_max_conn, 
        &config::Config::global().postgresql_options.fast_timeout
    ).await;

    let pool_long = config::create_pool(
        base_url, 
        &config::Config::global().postgresql_options.long_max_conn, 
        &config::Config::global().postgresql_options.long_timeout
    ).await;


	let redis_client  = redis::Client::open("redis://127.0.0.1:6379").expect("redis::Client::open FAILED");
	let red_man = redis_client.get_connection_manager().await.expect("redis_client.get_connection_manager() FAILED");

    let state = Arc::new(config::BackApiState {
        pool_fast,
        pool_long,
        config: config::Config::global(), 
		red_man
    });

	make_null_postgress_elements(&state).await.expect("err");

    let app: Router = Router::new()
        .route(
            ApiRoutes::AuthRegisterStep1.get_path(),
            post(register_step1_handler)
        ).route(
            ApiRoutes::AuthRegisterStep2.get_path(),
            post(register_step2_handler)
        ).route(
            ApiRoutes::AuthRestorePassword.get_path(),
            post(restore_by_password_handler)
        ).route(
            ApiRoutes::AuthRestoreTellCall.get_path(),
            post(make_session_by_tell_call_handler)
        )
        .route(
            ApiRoutes::AuthRestoreToken.get_path(),
            post(restore_by_token_handler)
        ).route(
            ApiRoutes::MchdLend.get_path(),
            post(register_mchd_hadler)
        ).route(
            ApiRoutes::MchdShowPowers.get_path(),
            post(show_powers_handler)
		).route(
			ApiRoutes::MchdVerivyPower.get_path(),
			post(verify_user_power_exist_handler)
		).route(
			ApiRoutes::SeederCompanys.get_path(), 
			post(seeder_gen_companys_handler)
		).route(
            ApiRoutes::SqlContractAddNew.get_path(), 
            post(sql_add_new_contract_handler)
        ).route(
			ApiRoutes::SqlCompanyGetOrParseInsertMany.get_path(), 
			post(get_or_parse_insert_company_many_handler)
		).route(
			ApiRoutes::SqlCompanyGetOrParseInsertOne.get_path(), 
			post(get_or_parse_insert_company_one_handler)
		).route(
            ApiRoutes::SqlComppanyAddByInnKpp.get_path(),
            post(sql_new_companys_handler)
		).route(
			ApiRoutes::SqlOperationAddMany.get_path(),
			post(sql_operations_add_many_handler)
        ).route(
            ApiRoutes::SqlPersonGetByInn.get_path(), 
            post(get_person_by_inn_handler)
        ).route(
			ApiRoutes::SqlSync.get_path(), 
			post(sql_sync_handler)
		)

        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.expect("msd");

    if let Ok(addr) = listener.local_addr() {
		Status::log(LL::Info, &format!("Сервер запущен на {}:{}", addr.ip(), addr.port()));
    }

    axum::serve(listener, app).await.expect("msg");
}

