use clap::{Arg, Command};

fn log_level_arg() -> Arg {
    Arg::new("log_level")
        .long("log-level")
        .short('l')
        .global(true)
        .value_name("LEVEL")
        .default_value("info")
        .help("Log level: error, warn, info, debug, trace")
}

pub fn clap_parser() -> Command {
    let tree_group = Command::new("tree")
        .about("Khepri tree operations")
        .subcommand_required(true)
        .subcommands(tree_subcommands());

    let projections_group = Command::new("projections")
        .about("Khepri projection operations")
        .subcommand_required(true)
        .subcommands(projection_subcommands());

    let store_group = Command::new("store")
        .about("Khepri store information")
        .subcommand_required(true)
        .subcommands(store_subcommands());

    Command::new("khepri-cli")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Khepri CLI - Browse Khepri trees and projections on running Erlang nodes")
        .subcommand_required(true)
        .arg(log_level_arg())
        .subcommand(tree_group)
        .subcommand(projections_group)
        .subcommand(store_group)
}

fn node_arg() -> Arg {
    Arg::new("node")
        .long("node")
        .short('n')
        .required(true)
        .value_name("NODE")
        .help("Target Erlang node name (e.g., rabbit@localhost)")
}

fn cookie_arg() -> Arg {
    Arg::new("erlang_cookie")
        .long("erlang-cookie")
        .short('c')
        .env("ERLANG_COOKIE")
        .value_name("COOKIE")
        .help("Erlang distribution cookie (defaults to ~/.erlang.cookie)")
}

fn pattern_arg() -> Arg {
    Arg::new("pattern")
        .long("pattern")
        .short('p')
        .value_name("REGEX")
        .help("Filter by regex pattern")
}

fn path_arg() -> Arg {
    Arg::new("path")
        .long("path")
        .value_name("PATH")
        .help("Path in the Khepri tree (e.g., rabbitmq/vhosts)")
}

fn store_id_arg() -> Arg {
    Arg::new("store_id")
        .long("store-id")
        .short('s')
        .value_name("STORE_ID")
        .default_value("rabbitmq_metadata")
        .help("Khepri store ID (default: rabbitmq_metadata)")
}

fn tree_subcommands() -> Vec<Command> {
    let list_cmd = Command::new("list")
        .about("List nodes in the Khepri tree")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(store_id_arg())
        .arg(path_arg())
        .arg(pattern_arg());

    let get_cmd = Command::new("get")
        .about("Get a specific node from the Khepri tree")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(store_id_arg())
        .arg(
            Arg::new("path")
                .long("path")
                .required(true)
                .value_name("PATH")
                .help("Path to the node (e.g., rabbitmq/vhosts/default)"),
        );

    let export_cmd = Command::new("export")
        .about("Export entire Khepri tree")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(store_id_arg())
        .arg(pattern_arg())
        .arg(
            Arg::new("format")
                .long("format")
                .short('f')
                .value_name("FORMAT")
                .default_value("text")
                .help("Output format: text, json"),
        );

    vec![list_cmd, get_cmd, export_cmd]
}

fn projection_subcommands() -> Vec<Command> {
    let list_cmd = Command::new("list")
        .about("List Khepri projections")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(pattern_arg());

    let dump_cmd = Command::new("dump")
        .about("Dump contents of a projection (ETS table)")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(
            Arg::new("name")
                .long("name")
                .required(true)
                .value_name("NAME")
                .help("Name of the projection to dump"),
        );

    let info_cmd = Command::new("info")
        .about("Get information about a projection")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(
            Arg::new("name")
                .long("name")
                .required(true)
                .value_name("NAME")
                .help("Name of the projection"),
        );

    vec![list_cmd, dump_cmd, info_cmd]
}

fn store_subcommands() -> Vec<Command> {
    let info_cmd = Command::new("info")
        .about("Get Khepri store information")
        .arg(node_arg())
        .arg(cookie_arg())
        .arg(store_id_arg());

    vec![info_cmd]
}
