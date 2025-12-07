use crate::api::{projections, store, tree};
use axum::Router;
use axum::http::header;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub node: Arc<str>,
    pub cookie: Arc<str>,
    pub store_id: Arc<str>,
}

impl AppState {
    pub fn new(node: String, cookie: String, store_id: String) -> Self {
        Self {
            node: Arc::from(node),
            cookie: Arc::from(cookie),
            store_id: Arc::from(store_id),
        }
    }
}

pub fn create_router(state: AppState) -> Router {
    let api_routes = Router::new()
        .route("/store/info", get(store::get_info))
        .route("/tree/list", get(tree::list_tree))
        .route("/tree/d3", get(tree::get_d3_tree))
        .route("/tree/export", get(tree::export_full_tree))
        .route("/tree/node/{*path}", get(tree::get_tree_node))
        .route("/projections/list", get(projections::list_all_projections))
        .route("/projections/{name}", get(projections::get_projection))
        .route(
            "/projections/{name}/contents",
            get(projections::get_projection_entries),
        )
        .with_state(state.clone());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let assets_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/frontend/dist/assets");

    Router::new()
        .route("/", get(spa_handler))
        .route("/tree", get(spa_handler))
        .route("/tree/{*path}", get(spa_handler))
        .route("/projections", get(spa_handler))
        .route("/projections/{name}", get(spa_handler))
        .route("/visual", get(spa_handler))
        .nest("/api/v1", api_routes)
        .nest_service("/assets", ServeDir::new(assets_dir))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

async fn spa_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        Html(include_str!("../frontend/dist/index.html")),
    )
}
