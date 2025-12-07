use khepri_web::cli::clap_parser;
use khepri_web::{AppState, create_router, get_erlang_cookie};
use std::net::SocketAddr;
use std::process::exit;
use tokio::net::TcpListener;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn init_logging() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "khepri_web=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

#[tokio::main]
async fn main() {
    init_logging();

    let matches = clap_parser().get_matches();

    let node = matches
        .get_one::<String>("node")
        .expect("node is required by clap")
        .clone();

    let explicit_cookie = matches
        .get_one::<String>("erlang_cookie")
        .map(|s| s.as_str());

    let cookie = match get_erlang_cookie(explicit_cookie) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            exit(1);
        }
    };

    let host = matches
        .get_one::<String>("host")
        .expect("host has default value")
        .clone();

    let port: u16 = matches
        .get_one::<String>("port")
        .expect("port has default value")
        .parse()
        .expect("Invalid port number");

    let store_id = matches
        .get_one::<String>("store_id")
        .expect("store_id has default value")
        .clone();

    let state = AppState::new(node.clone(), cookie, store_id.clone());
    let router = create_router(state);

    let addr: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .expect("Invalid address");

    tracing::info!("Starting Khepri Browser web server");
    tracing::info!("Target node: {}", node);
    tracing::info!("Store ID: {}", store_id);
    tracing::info!("Listening on http://{}", addr);

    let listener = TcpListener::bind(addr).await.expect("Failed to bind");

    axum::serve(listener, router).await.expect("Server error");
}
