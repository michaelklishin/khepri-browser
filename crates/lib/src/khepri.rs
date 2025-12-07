use crate::errors::{Error, Result};
use edp_node::Node;
use erltf::{KeyValueAccess, OwnedTerm, erl_atom, erl_atoms, erl_map};
use erltf_serde::from_term;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fmt;

pub const DEFAULT_STORE_ID: &str = "rabbitmq_metadata";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KhepriStoreInfo {
    pub store_id: String,
    pub members: Vec<String>,
    pub leader: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KhepriTreeNode {
    pub path: Vec<String>,
    pub path_string: String,
    pub payload_version: u64,
    pub child_list_version: u64,
    pub has_payload: bool,
    pub payload: Option<String>,
    pub children: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KhepriProjectionInfo {
    pub name: String,
    pub pattern: String,
    pub ets_table: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KhepriTreeResponse {
    pub root: KhepriTreeNode,
    pub nodes: Vec<KhepriTreeNode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableType {
    Set,
    OrderedSet,
    Bag,
    DuplicateBag,
}

impl fmt::Display for TableType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableType::Set => write!(f, "set"),
            TableType::OrderedSet => write!(f, "ordered_set"),
            TableType::Bag => write!(f, "bag"),
            TableType::DuplicateBag => write!(f, "duplicate_bag"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protection {
    Public,
    Protected,
    Private,
}

impl fmt::Display for Protection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Protection::Public => write!(f, "public"),
            Protection::Protected => write!(f, "protected"),
            Protection::Private => write!(f, "private"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtsTableInfo {
    pub name: String,
    pub table_type: TableType,
    pub size: u64,
    pub memory_bytes: u64,
    pub owner: String,
    pub protection: Protection,
}

#[derive(Debug, Deserialize)]
struct EtsTableInfoPartial {
    name: String,
    #[serde(rename = "type")]
    table_type: TableType,
    size: u64,
    memory: u64,
    protection: Protection,
}

fn generate_local_node_name() -> String {
    let mut rng = rand::rng();
    let suffix: u32 = rng.random_range(10000..99999);
    let host = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "localhost".to_string());
    format!("khepri_browser_{}@{}", suffix, host)
}

async fn create_connected_node(remote_node: &str, cookie: &str) -> Result<Node> {
    let local_name = generate_local_node_name();
    let mut node = Node::new_hidden(&local_name, cookie);
    node.start(0).await?;
    node.connect(remote_node).await?;
    Ok(node)
}

async fn get_word_size(node: &Node, remote_node: &str) -> Result<u64> {
    let word_size = node
        .rpc_call(
            remote_node,
            "erlang",
            "system_info",
            vec![erl_atom!("wordsize")],
        )
        .await?;

    match word_size {
        OwnedTerm::Integer(n) if n > 0 => Ok(n as u64),
        other => Err(Error::UnexpectedResponse(format!(
            "Expected positive integer for wordsize, got: {}",
            other
        ))),
    }
}

fn path_to_string(path: &[String]) -> String {
    if path.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", path.join("/"))
    }
}

fn term_to_path_component(term: &OwnedTerm) -> String {
    match term {
        OwnedTerm::Atom(atom) => atom.as_str().to_string(),
        OwnedTerm::Binary(bytes) => String::from_utf8_lossy(bytes).to_string(),
        OwnedTerm::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn term_to_path(term: &OwnedTerm) -> Vec<String> {
    match term {
        OwnedTerm::List(items) => items.iter().map(term_to_path_component).collect(),
        OwnedTerm::Nil => vec![],
        _ => vec![term_to_path_component(term)],
    }
}

fn parse_node_props(props: &OwnedTerm) -> (u64, u64, bool) {
    let payload_version = props.kv_get_i64_or("payload_version", 1) as u64;
    let child_list_version = props.kv_get_i64_or("child_list_version", 1) as u64;
    let has_payload = props.kv_get("data").is_some();

    (payload_version, child_list_version, has_payload)
}

pub async fn get_store_info(
    remote_node: &str,
    cookie: &str,
    store_id: &str,
) -> Result<KhepriStoreInfo> {
    let node = create_connected_node(remote_node, cookie).await?;

    let info = node
        .rpc_call(remote_node, "khepri", "info", vec![erl_atom!(store_id)])
        .await?;

    let returned_store_id = info
        .kv_get("store_id")
        .map(|t| t.to_string())
        .unwrap_or_else(|| store_id.to_string());

    let members = info
        .kv_get("members")
        .and_then(|t| t.as_list())
        .map(|list| list.iter().map(|m| m.to_string()).collect())
        .unwrap_or_default();

    let leader = info.kv_get("leader").map(|t| t.to_string());

    Ok(KhepriStoreInfo {
        store_id: returned_store_id,
        members,
        leader,
    })
}

pub async fn get_tree(
    remote_node: &str,
    cookie: &str,
    store_id: &str,
    path: Option<&[&str]>,
) -> Result<KhepriTreeResponse> {
    let node = create_connected_node(remote_node, cookie).await?;

    // Use Unix-style path pattern - Khepri converts this to native path internally
    let pattern = match path {
        Some(components) => {
            let path_str = format!("/{}/*", components.join("/"));
            OwnedTerm::String(path_str)
        }
        None => OwnedTerm::String("/*".to_string()),
    };

    let opts = erl_map! {
        erl_atom!("props_to_return") => erl_atoms!("payload", "payload_version", "child_list_version", "child_names")
    };

    let result = node
        .rpc_call(
            remote_node,
            "khepri_adv",
            "get_many",
            vec![erl_atom!(store_id), pattern, opts],
        )
        .await?;

    log::debug!("khepri_adv:get_many response: {}", result);

    let mut nodes = Vec::new();
    let base_path: Vec<String> = path
        .map(|p| p.iter().map(|s| s.to_string()).collect())
        .unwrap_or_default();

    if let OwnedTerm::Tuple(tuple_elems) = &result
        && tuple_elems.len() >= 2
        && tuple_elems[0].is_atom_with_name("ok")
        && let OwnedTerm::Map(results_map) = &tuple_elems[1]
    {
        for (path_term, props_term) in results_map {
            let node_path = term_to_path(path_term);
            let (payload_version, child_list_version, has_payload) = parse_node_props(props_term);

            let payload = if has_payload {
                props_term.kv_get("data").map(|d| d.to_string())
            } else {
                None
            };

            let children = props_term
                .kv_get("child_names")
                .and_then(|t| t.as_list())
                .map(|list| list.iter().map(term_to_path_component).collect())
                .unwrap_or_default();

            nodes.push(KhepriTreeNode {
                path_string: path_to_string(&node_path),
                path: node_path,
                payload_version,
                child_list_version,
                has_payload,
                payload,
                children,
            });
        }
    }

    let root = KhepriTreeNode {
        path: base_path.clone(),
        path_string: path_to_string(&base_path),
        payload_version: 1,
        child_list_version: 1,
        has_payload: false,
        payload: None,
        children: nodes
            .iter()
            .map(|n| n.path.last().cloned().unwrap_or_default())
            .collect(),
    };

    Ok(KhepriTreeResponse { root, nodes })
}

pub async fn get_node(
    remote_node: &str,
    cookie: &str,
    store_id: &str,
    path: &[&str],
) -> Result<KhepriTreeNode> {
    let node = create_connected_node(remote_node, cookie).await?;

    let path_term = OwnedTerm::list(path.iter().map(|&s| erl_atom!(s)).collect());

    let opts = erl_map! {
        erl_atom!("props_to_return") => erl_atoms!("payload", "payload_version", "child_list_version", "child_names")
    };

    let result = node
        .rpc_call(
            remote_node,
            "khepri_adv",
            "get",
            vec![erl_atom!(store_id), path_term, opts],
        )
        .await?;

    if let OwnedTerm::Tuple(tuple_elems) = &result
        && tuple_elems.len() >= 2
    {
        if tuple_elems[0].is_atom_with_name("ok") {
            let props_term = &tuple_elems[1];
            let (payload_version, child_list_version, has_payload) = parse_node_props(props_term);

            let payload = if has_payload {
                props_term.kv_get("data").map(|d| d.to_string())
            } else {
                None
            };

            let children = props_term
                .kv_get("child_names")
                .and_then(|t| t.as_list())
                .map(|list| list.iter().map(term_to_path_component).collect())
                .unwrap_or_default();

            let path_vec: Vec<String> = path.iter().map(|s| s.to_string()).collect();

            return Ok(KhepriTreeNode {
                path_string: path_to_string(&path_vec),
                path: path_vec,
                payload_version,
                child_list_version,
                has_payload,
                payload,
                children,
            });
        } else if tuple_elems[0].is_atom_with_name("error") {
            return Err(Error::PathNotFound(path.join("/")));
        }
    }

    Err(Error::UnexpectedResponse(format!(
        "Unexpected response from khepri:get: {}",
        result
    )))
}

pub async fn list_projections(
    remote_node: &str,
    cookie: &str,
) -> Result<Vec<KhepriProjectionInfo>> {
    let node = create_connected_node(remote_node, cookie).await?;

    let result = node.rpc_call(remote_node, "ets", "all", vec![]).await?;

    let table_refs = result.try_into_list()?;
    let mut projections = Vec::new();

    for table_ref in &table_refs {
        let name = match table_ref {
            OwnedTerm::Atom(atom) => atom.as_str().to_string(),
            _ => continue,
        };

        if name.starts_with("rabbit_khepri_") || name.starts_with("khepri_") {
            projections.push(KhepriProjectionInfo {
                name: name.clone(),
                pattern: String::new(),
                ets_table: name,
            });
        }
    }

    projections.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(projections)
}

fn parse_table_info(info_list: OwnedTerm, word_size: u64) -> Result<EtsTableInfo> {
    let owner = info_list
        .kv_get("owner")
        .map(|t| t.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let info_map = info_list.to_map_recursive()?;
    let partial: EtsTableInfoPartial = from_term(&info_map)?;

    Ok(EtsTableInfo {
        name: partial.name,
        table_type: partial.table_type,
        size: partial.size,
        memory_bytes: partial.memory * word_size,
        owner,
        protection: partial.protection,
    })
}

pub async fn get_projection_contents(
    remote_node: &str,
    cookie: &str,
    projection_name: &str,
) -> Result<Vec<OwnedTerm>> {
    let node = create_connected_node(remote_node, cookie).await?;

    let table_ref = erl_atom!(projection_name);

    let info = node
        .rpc_call(remote_node, "ets", "info", vec![table_ref.clone()])
        .await?;

    if info.is_undefined() {
        return Err(Error::ProjectionNotFound(projection_name.to_string()));
    }

    let entries = node
        .rpc_call(remote_node, "ets", "tab2list", vec![table_ref])
        .await?;

    Ok(entries.try_into_list()?)
}

pub async fn get_projection_info(
    remote_node: &str,
    cookie: &str,
    projection_name: &str,
) -> Result<EtsTableInfo> {
    let node = create_connected_node(remote_node, cookie).await?;
    let word_size = get_word_size(&node, remote_node).await?;

    let info = node
        .rpc_call(remote_node, "ets", "info", vec![erl_atom!(projection_name)])
        .await?;

    if info.is_undefined() {
        return Err(Error::ProjectionNotFound(projection_name.to_string()));
    }

    parse_table_info(info, word_size)
}

pub async fn export_tree(
    remote_node: &str,
    cookie: &str,
    store_id: &str,
) -> Result<Vec<KhepriTreeNode>> {
    let node = create_connected_node(remote_node, cookie).await?;

    // Use Unix-style path pattern with ** for recursive match
    let pattern = OwnedTerm::String("/**".to_string());

    let opts = erl_map! {
        erl_atom!("props_to_return") => erl_atoms!("payload", "payload_version", "child_list_version", "child_names")
    };

    let result = node
        .rpc_call(
            remote_node,
            "khepri_adv",
            "get_many",
            vec![erl_atom!(store_id), pattern, opts],
        )
        .await?;

    log::debug!("khepri_adv:get_many (export) response: {}", result);

    let mut nodes = Vec::new();

    if let OwnedTerm::Tuple(tuple_elems) = &result
        && tuple_elems.len() >= 2
        && tuple_elems[0].is_atom_with_name("ok")
        && let OwnedTerm::Map(results_map) = &tuple_elems[1]
    {
        for (path_term, props_term) in results_map {
            let node_path = term_to_path(path_term);
            let (payload_version, child_list_version, has_payload) = parse_node_props(props_term);

            let payload = if has_payload {
                props_term.kv_get("data").map(|d| d.to_string())
            } else {
                None
            };

            let children = props_term
                .kv_get("child_names")
                .and_then(|t| t.as_list())
                .map(|list| list.iter().map(term_to_path_component).collect())
                .unwrap_or_default();

            nodes.push(KhepriTreeNode {
                path_string: path_to_string(&node_path),
                path: node_path,
                payload_version,
                child_list_version,
                has_payload,
                payload,
                children,
            });
        }
    }

    nodes.sort_by(|a, b| a.path_string.cmp(&b.path_string));
    Ok(nodes)
}
