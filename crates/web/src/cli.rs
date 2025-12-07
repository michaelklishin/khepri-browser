use clap::{Arg, Command};

pub fn clap_parser() -> Command {
    Command::new("khepri-web")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Khepri Web - Web interface for browsing Khepri trees and projections")
        .arg(
            Arg::new("node")
                .long("node")
                .short('n')
                .required(true)
                .value_name("NODE")
                .help("Target Erlang node name (e.g., rabbit@localhost)"),
        )
        .arg(
            Arg::new("erlang_cookie")
                .long("erlang-cookie")
                .short('c')
                .env("ERLANG_COOKIE")
                .value_name("COOKIE")
                .help("Erlang distribution cookie (defaults to ~/.erlang.cookie)"),
        )
        .arg(
            Arg::new("host")
                .long("host")
                .short('H')
                .value_name("HOST")
                .default_value("127.0.0.1")
                .help("Host address to bind to"),
        )
        .arg(
            Arg::new("port")
                .long("port")
                .short('p')
                .value_name("PORT")
                .default_value("15693")
                .help("Port to listen on"),
        )
        .arg(
            Arg::new("store_id")
                .long("store-id")
                .short('s')
                .value_name("STORE_ID")
                .default_value("rabbitmq_metadata")
                .help("Khepri store ID (default: rabbitmq_metadata)"),
        )
}
