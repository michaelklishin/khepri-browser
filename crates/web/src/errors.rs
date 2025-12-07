use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("Khepri error: {0}")]
    Khepri(#[from] khepri_lib::Error),
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            ServerError::Khepri(khepri_lib::Error::PathNotFound(_)) => {
                (StatusCode::NOT_FOUND, self.to_string())
            }
            ServerError::Khepri(khepri_lib::Error::ProjectionNotFound(_)) => {
                (StatusCode::NOT_FOUND, self.to_string())
            }
            ServerError::Khepri(khepri_lib::Error::StoreNotFound(_)) => {
                (StatusCode::NOT_FOUND, self.to_string())
            }
            ServerError::Khepri(khepri_lib::Error::CookieNotFound(_)) => {
                (StatusCode::UNAUTHORIZED, self.to_string())
            }
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        let body = Json(json!({ "error": error_message }));
        (status, body).into_response()
    }
}

pub type ServerResult<T> = Result<T, ServerError>;
