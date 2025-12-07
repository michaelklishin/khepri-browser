use crate::errors::ServerResult;
use crate::server::AppState;
use axum::Json;
use axum::extract::{Path, State};
use khepri_lib::{
    EtsTableInfo, KhepriProjectionInfo, get_projection_contents, get_projection_info,
    list_projections,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ProjectionsListResponse {
    pub projections: Vec<KhepriProjectionInfo>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct ProjectionInfoResponse {
    pub info: EtsTableInfo,
}

#[derive(Debug, Serialize)]
pub struct ProjectionEntry {
    pub index: usize,
    pub entry: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectionContentsResponse {
    pub projection_name: String,
    pub entries: Vec<ProjectionEntry>,
    pub total: usize,
}

pub async fn list_all_projections(
    State(state): State<AppState>,
) -> ServerResult<Json<ProjectionsListResponse>> {
    let projections = list_projections(&state.node, &state.cookie).await?;

    Ok(Json(ProjectionsListResponse {
        total: projections.len(),
        projections,
    }))
}

pub async fn get_projection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> ServerResult<Json<ProjectionInfoResponse>> {
    let info = get_projection_info(&state.node, &state.cookie, &name).await?;

    Ok(Json(ProjectionInfoResponse { info }))
}

pub async fn get_projection_entries(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> ServerResult<Json<ProjectionContentsResponse>> {
    let entries = get_projection_contents(&state.node, &state.cookie, &name).await?;

    let entries: Vec<ProjectionEntry> = entries
        .into_iter()
        .enumerate()
        .map(|(i, e)| ProjectionEntry {
            index: i + 1,
            entry: e.to_string(),
        })
        .collect();

    Ok(Json(ProjectionContentsResponse {
        projection_name: name,
        total: entries.len(),
        entries,
    }))
}
