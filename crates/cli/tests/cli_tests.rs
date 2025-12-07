use khepri_cli::cli::clap_parser;

#[test]
fn test_tree_list_requires_node() {
    let result = clap_parser().try_get_matches_from(["khepri-cli", "tree", "list"]);
    assert!(result.is_err());
}

#[test]
fn test_tree_list_with_node() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "list",
        "--node",
        "rabbit@localhost",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let list_matches = tree_matches.subcommand_matches("list").unwrap();
    assert_eq!(
        list_matches.get_one::<String>("node").map(|s| s.as_str()),
        Some("rabbit@localhost")
    );
}

#[test]
fn test_tree_get_requires_path() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "get",
        "--node",
        "rabbit@localhost",
    ]);
    assert!(result.is_err());
}

#[test]
fn test_tree_get_with_path() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "get",
        "--node",
        "rabbit@localhost",
        "--path",
        "rabbitmq/vhosts",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let get_matches = tree_matches.subcommand_matches("get").unwrap();
    assert_eq!(
        get_matches.get_one::<String>("path").map(|s| s.as_str()),
        Some("rabbitmq/vhosts")
    );
}

#[test]
fn test_projections_list_requires_node() {
    let result = clap_parser().try_get_matches_from(["khepri-cli", "projections", "list"]);
    assert!(result.is_err());
}

#[test]
fn test_projections_dump_requires_name() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "projections",
        "dump",
        "--node",
        "rabbit@localhost",
    ]);
    assert!(result.is_err());
}

#[test]
fn test_projections_dump_with_name() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "projections",
        "dump",
        "--node",
        "rabbit@localhost",
        "--name",
        "rabbit_khepri_exchange",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let proj_matches = matches.subcommand_matches("projections").unwrap();
    let dump_matches = proj_matches.subcommand_matches("dump").unwrap();
    assert_eq!(
        dump_matches.get_one::<String>("name").map(|s| s.as_str()),
        Some("rabbit_khepri_exchange")
    );
}

#[test]
fn test_store_info_requires_node() {
    let result = clap_parser().try_get_matches_from(["khepri-cli", "store", "info"]);
    assert!(result.is_err());
}

#[test]
fn test_store_info_with_node() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "store",
        "info",
        "--node",
        "rabbit@localhost",
    ]);
    assert!(result.is_ok());
}

#[test]
fn test_erlang_cookie_arg() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "list",
        "--node",
        "rabbit@localhost",
        "--erlang-cookie",
        "mysecret",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let list_matches = tree_matches.subcommand_matches("list").unwrap();
    assert_eq!(
        list_matches
            .get_one::<String>("erlang_cookie")
            .map(|s| s.as_str()),
        Some("mysecret")
    );
}

#[test]
fn test_pattern_arg() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "list",
        "--node",
        "rabbit@localhost",
        "--pattern",
        "^rabbitmq",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let list_matches = tree_matches.subcommand_matches("list").unwrap();
    assert_eq!(
        list_matches
            .get_one::<String>("pattern")
            .map(|s| s.as_str()),
        Some("^rabbitmq")
    );
}

#[test]
fn test_tree_export_format_default() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "export",
        "--node",
        "rabbit@localhost",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let export_matches = tree_matches.subcommand_matches("export").unwrap();
    assert_eq!(
        export_matches
            .get_one::<String>("format")
            .map(|s| s.as_str()),
        Some("text")
    );
}

#[test]
fn test_tree_export_format_json() {
    let result = clap_parser().try_get_matches_from([
        "khepri-cli",
        "tree",
        "export",
        "--node",
        "rabbit@localhost",
        "--format",
        "json",
    ]);
    assert!(result.is_ok());

    let matches = result.unwrap();
    let tree_matches = matches.subcommand_matches("tree").unwrap();
    let export_matches = tree_matches.subcommand_matches("export").unwrap();
    assert_eq!(
        export_matches
            .get_one::<String>("format")
            .map(|s| s.as_str()),
        Some("json")
    );
}
