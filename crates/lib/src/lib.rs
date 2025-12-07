pub mod errors;
pub mod khepri;

use regex::Regex;
use std::fs;
use std::path::PathBuf;

pub use errors::{Error, Result};
pub use khepri::{
    DEFAULT_STORE_ID, EtsTableInfo, KhepriProjectionInfo, KhepriStoreInfo, KhepriTreeNode,
    KhepriTreeResponse, Protection, TableType, export_tree, get_node, get_projection_contents,
    get_projection_info, get_store_info, get_tree, list_projections,
};

pub fn filter_projections(
    projections: Vec<KhepriProjectionInfo>,
    pattern: Option<&Regex>,
) -> Vec<KhepriProjectionInfo> {
    match pattern {
        Some(re) => projections
            .into_iter()
            .filter(|p| re.is_match(&p.name))
            .collect(),
        None => projections,
    }
}

pub fn filter_nodes(nodes: Vec<KhepriTreeNode>, pattern: Option<&Regex>) -> Vec<KhepriTreeNode> {
    match pattern {
        Some(re) => nodes
            .into_iter()
            .filter(|n| re.is_match(&n.path_string))
            .collect(),
        None => nodes,
    }
}

pub fn get_erlang_cookie(explicit_cookie: Option<&str>) -> Result<String> {
    if let Some(cookie) = explicit_cookie {
        return Ok(cookie.to_string());
    }

    let cookie_path = dirs::home_dir()
        .map(|h| h.join(".erlang.cookie"))
        .unwrap_or_else(|| PathBuf::from("~/.erlang.cookie"));

    fs::read_to_string(&cookie_path)
        .map(|s| s.trim().to_string())
        .map_err(|_| {
            Error::CookieNotFound(format!(
                "Could not read {}. Provide --erlang-cookie or set ERLANG_COOKIE",
                cookie_path.display()
            ))
        })
}
