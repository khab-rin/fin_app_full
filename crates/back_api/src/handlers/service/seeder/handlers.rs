use std::sync::Arc;

use axum::{Json, extract::State};

use shared_lib::Status;
use shared_lib::primitives::frozen::text::CompInn;
use shared_lib::sql_models::company::implements::Company;


use crate::config::BackApiState;
use crate::db::data_seeder::dadata::get_dadata_companys;

pub async fn seeder_gen_companys_handler(
    State(state) : State<Arc<BackApiState>>,
    Json(payload) : Json<Vec<CompInn>>
) -> Result<Json<Vec<Company>>, Status> {

    let res = get_dadata_companys(&state, &payload).await?;

    Ok(Json(res))
}