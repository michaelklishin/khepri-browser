use axum::http::StatusCode;
use axum::response::IntoResponse;
use khepri_lib::Error as KhepriError;
use khepri_web::errors::ServerError;

#[test]
fn test_path_not_found_returns_404() {
    let error = ServerError::from(KhepriError::PathNotFound("missing/path".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn test_projection_not_found_returns_404() {
    let error = ServerError::from(KhepriError::ProjectionNotFound("missing_table".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn test_store_not_found_returns_404() {
    let error = ServerError::from(KhepriError::StoreNotFound("missing_store".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn test_cookie_not_found_returns_401() {
    let error = ServerError::from(KhepriError::CookieNotFound("no cookie".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn test_unexpected_response_returns_500() {
    let error = ServerError::from(KhepriError::UnexpectedResponse("bad data".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn test_invalid_pattern_returns_500() {
    let error = ServerError::from(KhepriError::InvalidPattern("bad regex".to_string()));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}
