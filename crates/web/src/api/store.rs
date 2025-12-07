use crate::errors::ServerResult;
use crate::server::AppState;
use axum::Json;
use axum::extract::State;
use khepri_lib::{KhepriStoreInfo, get_store_info};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct StoreInfoResponse {
    pub info: KhepriStoreInfo,
}

pub async fn get_info(State(state): State<AppState>) -> ServerResult<Json<StoreInfoResponse>> {
    let info = get_store_info(&state.node, &state.cookie, &state.store_id).await?;

    Ok(Json(StoreInfoResponse { info }))
}
