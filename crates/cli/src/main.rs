use clap::ArgMatches;
use khepri_cli::cli::clap_parser;
use khepri_cli::output;
use khepri_cli::{
    DEFAULT_STORE_ID, Error, Result, export_tree, filter_nodes, filter_projections,
    get_erlang_cookie, get_node, get_projection_contents, get_projection_info, get_store_info,
    get_tree, list_projections,
};
use log::LevelFilter;
use regex::Regex;
use std::io::stderr;
use std::process::exit;
use sysexits::ExitCode;

fn parse_log_level(level: &str) -> LevelFilter {
    match level.to_lowercase().as_str() {
        "error" => LevelFilter::Error,
        "warn" => LevelFilter::Warn,
        "info" => LevelFilter::Info,
        "debug" => LevelFilter::Debug,
        "trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    }
}

fn init_logging(level: LevelFilter) {
    fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{}][{}] {}",
                record.level(),
                record.target(),
                message
            ))
        })
        .level(level)
        .level_for("edp_node", LevelFilter::Warn)
        .level_for("edp_client", LevelFilter::Warn)
        .chain(stderr())
        .apply()
        .unwrap_or_else(|e| {
            eprintln!("Failed to initialize logging: {}", e);
            exit(1);
        });
}

#[tokio::main]
async fn main() {
    let matches = clap_parser().get_matches();

    let log_level = matches
        .get_one::<String>("log_level")
        .map(|s| parse_log_level(s))
        .unwrap_or(LevelFilter::Info);

    init_logging(log_level);

    let exit_code = match matches.subcommand() {
        Some(("tree", sub_matches)) => handle_tree_command(sub_matches).await,
        Some(("projections", sub_matches)) => handle_projections_command(sub_matches).await,
        Some(("store", sub_matches)) => handle_store_command(sub_matches).await,
        _ => {
            eprintln!("Unknown command. Use --help for usage information.");
            ExitCode::Usage
        }
    };

    exit(exit_code as i32);
}

async fn handle_tree_command(args: &ArgMatches) -> ExitCode {
    match args.subcommand() {
        Some(("list", sub_matches)) => handle_tree_list(sub_matches).await,
        Some(("get", sub_matches)) => handle_tree_get(sub_matches).await,
        Some(("export", sub_matches)) => handle_tree_export(sub_matches).await,
        _ => {
            eprintln!("Unknown tree subcommand. Use --help for usage information.");
            ExitCode::Usage
        }
    }
}

async fn handle_projections_command(args: &ArgMatches) -> ExitCode {
    match args.subcommand() {
        Some(("list", sub_matches)) => handle_projections_list(sub_matches).await,
        Some(("dump", sub_matches)) => handle_projections_dump(sub_matches).await,
        Some(("info", sub_matches)) => handle_projections_info(sub_matches).await,
        _ => {
            eprintln!("Unknown projections subcommand. Use --help for usage information.");
            ExitCode::Usage
        }
    }
}

async fn handle_store_command(args: &ArgMatches) -> ExitCode {
    match args.subcommand() {
        Some(("info", sub_matches)) => handle_store_info(sub_matches).await,
        _ => {
            eprintln!("Unknown store subcommand. Use --help for usage information.");
            ExitCode::Usage
        }
    }
}

fn handle_result(result: Result<()>, operation: &str) -> ExitCode {
    match result {
        Ok(()) => ExitCode::Ok,
        Err(e) => {
            log::error!("Failed to {}: {}", operation, e);
            eprintln!("Error: {}", e);
            ExitCode::Software
        }
    }
}

fn resolve_erlang_cookie(args: &ArgMatches) -> Result<String> {
    let explicit = args.get_one::<String>("erlang_cookie").map(|s| s.as_str());
    get_erlang_cookie(explicit)
}

fn get_pattern_filter(args: &ArgMatches) -> Result<Option<Regex>> {
    args.get_one::<String>("pattern")
        .map(|p| Regex::new(p).map_err(|e| Error::InvalidPattern(e.to_string())))
        .transpose()
}

fn parse_path(path_str: &str) -> Vec<&str> {
    path_str.split('/').filter(|s| !s.is_empty()).collect()
}

fn get_store_id(args: &ArgMatches) -> &str {
    args.get_one::<String>("store_id")
        .map(|s| s.as_str())
        .unwrap_or(DEFAULT_STORE_ID)
}

async fn handle_tree_list(args: &ArgMatches) -> ExitCode {
    handle_result(do_tree_list(args).await, "list tree nodes")
}

async fn do_tree_list(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let pattern = get_pattern_filter(args)?;
    let store_id = get_store_id(args);

    let path: Option<Vec<&str>> = args.get_one::<String>("path").map(|p| parse_path(p));

    let tree = get_tree(node, &cookie, store_id, path.as_deref()).await?;
    let nodes = filter_nodes(tree.nodes, pattern.as_ref());
    output::print_tree_nodes(nodes);

    Ok(())
}

async fn handle_tree_get(args: &ArgMatches) -> ExitCode {
    handle_result(do_tree_get(args).await, "get tree node")
}

async fn do_tree_get(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let store_id = get_store_id(args);
    let path_str = args
        .get_one::<String>("path")
        .expect("path is required by clap");

    let path: Vec<&str> = parse_path(path_str);
    let tree_node = get_node(node, &cookie, store_id, &path).await?;
    output::print_tree_node(&tree_node);

    Ok(())
}

async fn handle_tree_export(args: &ArgMatches) -> ExitCode {
    handle_result(do_tree_export(args).await, "export tree")
}

async fn do_tree_export(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let store_id = get_store_id(args);
    let pattern = get_pattern_filter(args)?;
    let format = args
        .get_one::<String>("format")
        .map(|s| s.as_str())
        .unwrap_or("text");

    let nodes = export_tree(node, &cookie, store_id).await?;
    let nodes = filter_nodes(nodes, pattern.as_ref());

    match format {
        "json" => output::print_tree_export_json(nodes),
        _ => output::print_tree_export_text(nodes),
    }

    Ok(())
}

async fn handle_projections_list(args: &ArgMatches) -> ExitCode {
    handle_result(do_projections_list(args).await, "list projections")
}

async fn do_projections_list(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let pattern = get_pattern_filter(args)?;

    let projections = list_projections(node, &cookie).await?;
    let projections = filter_projections(projections, pattern.as_ref());
    output::print_projections_list(projections);

    Ok(())
}

async fn handle_projections_dump(args: &ArgMatches) -> ExitCode {
    handle_result(do_projections_dump(args).await, "dump projection")
}

async fn do_projections_dump(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let name = args
        .get_one::<String>("name")
        .expect("name is required by clap");

    let entries = get_projection_contents(node, &cookie, name).await?;
    output::print_projection_dump(name, entries);

    Ok(())
}

async fn handle_projections_info(args: &ArgMatches) -> ExitCode {
    handle_result(do_projections_info(args).await, "get projection info")
}

async fn do_projections_info(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let name = args
        .get_one::<String>("name")
        .expect("name is required by clap");

    let info = get_projection_info(node, &cookie, name).await?;
    output::print_projection_info(&info);

    Ok(())
}

async fn handle_store_info(args: &ArgMatches) -> ExitCode {
    handle_result(do_store_info(args).await, "get store info")
}

async fn do_store_info(args: &ArgMatches) -> Result<()> {
    let node = args
        .get_one::<String>("node")
        .expect("node is required by clap");
    let cookie = resolve_erlang_cookie(args)?;
    let store_id = get_store_id(args);

    let info = get_store_info(node, &cookie, store_id).await?;
    output::print_store_info(&info);

    Ok(())
}
