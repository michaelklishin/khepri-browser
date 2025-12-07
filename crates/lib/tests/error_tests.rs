use khepri_lib::Error;

#[test]
fn test_cookie_not_found_error_display() {
    let error = Error::CookieNotFound("~/.erlang.cookie not readable".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Cookie not found"));
    assert!(msg.contains("~/.erlang.cookie"));
}

#[test]
fn test_invalid_pattern_error_display() {
    let error = Error::InvalidPattern("unclosed group".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Invalid regex"));
    assert!(msg.contains("unclosed group"));
}

#[test]
fn test_store_not_found_error_display() {
    let error = Error::StoreNotFound("my_store".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Store not found"));
    assert!(msg.contains("my_store"));
}

#[test]
fn test_path_not_found_error_display() {
    let error = Error::PathNotFound("rabbitmq/vhosts/missing".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Path not found"));
    assert!(msg.contains("rabbitmq/vhosts/missing"));
}

#[test]
fn test_projection_not_found_error_display() {
    let error = Error::ProjectionNotFound("nonexistent_projection".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Projection not found"));
    assert!(msg.contains("nonexistent_projection"));
}

#[test]
fn test_unexpected_response_error_display() {
    let error = Error::UnexpectedResponse("got nil instead of tuple".to_string());
    let msg = error.to_string();
    assert!(msg.contains("Unexpected response"));
    assert!(msg.contains("got nil instead of tuple"));
}

#[test]
fn test_error_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Error>();
}
