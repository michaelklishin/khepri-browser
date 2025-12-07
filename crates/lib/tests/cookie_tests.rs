use khepri_lib::{Error, get_erlang_cookie};

#[test]
fn test_explicit_cookie_is_used() {
    let result = get_erlang_cookie(Some("explicit_cookie"));
    assert_eq!(result.unwrap(), "explicit_cookie");
}

#[test]
fn test_cookie_preserves_value() {
    let result = get_erlang_cookie(Some("my-secret-cookie"));
    assert_eq!(result.unwrap(), "my-secret-cookie");
}

#[test]
fn test_cookie_file_not_found_error() {
    // SAFETY: This test runs in isolation and doesn't conflict with other tests
    // that might read HOME concurrently.
    unsafe {
        std::env::set_var("HOME", "/nonexistent/path/that/does/not/exist");
    }
    let result = get_erlang_cookie(None);
    unsafe {
        std::env::remove_var("HOME");
    }

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(matches!(err, Error::CookieNotFound(_)));
}
