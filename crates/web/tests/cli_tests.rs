use khepri_web::cli::clap_parser;

#[test]
fn test_web_requires_node() {
    let result = clap_parser().try_get_matches_from(["khepri-web"]);
    assert!(result.is_err());
}

#[test]
fn test_web_with_node() {
    let result = clap_parser().try_get_matches_from(["khepri-web", "--node", "rabbit@localhost"]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    assert_eq!(
        matches.get_one::<String>("node").map(|s| s.as_str()),
        Some("rabbit@localhost")
    );
}

#[test]
fn test_web_default_host() {
    let result = clap_parser().try_get_matches_from(["khepri-web", "--node", "rabbit@localhost"]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    assert_eq!(
        matches.get_one::<String>("host").map(|s| s.as_str()),
        Some("127.0.0.1")
    );
}

#[test]
fn test_web_default_port() {
    let result = clap_parser().try_get_matches_from(["khepri-web", "--node", "rabbit@localhost"]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    assert_eq!(
        matches.get_one::<String>("port").map(|s| s.as_str()),
        Some("15693")
    );
}

#[test]
fn test_web_custom_host_port() {
    let result = clap_parser().try_get_matches_from([
        "khepri-web",
        "--node",
        "rabbit@localhost",
        "--host",
        "0.0.0.0",
        "--port",
        "8080",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    assert_eq!(
        matches.get_one::<String>("host").map(|s| s.as_str()),
        Some("0.0.0.0")
    );
    assert_eq!(
        matches.get_one::<String>("port").map(|s| s.as_str()),
        Some("8080")
    );
}

#[test]
fn test_web_with_cookie() {
    let result = clap_parser().try_get_matches_from([
        "khepri-web",
        "--node",
        "rabbit@localhost",
        "--erlang-cookie",
        "mysecret",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    assert_eq!(
        matches
            .get_one::<String>("erlang_cookie")
            .map(|s| s.as_str()),
        Some("mysecret")
    );
}
