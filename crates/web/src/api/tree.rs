use std::collections::HashMap;

use crate::errors::ServerResult;
use crate::server::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use khepri_lib::{KhepriTreeNode, export_tree, get_node, get_tree};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct TreeQuery {
    pub path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TreeListResponse {
    pub root: KhepriTreeNode,
    pub nodes: Vec<KhepriTreeNode>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct TreeNodeResponse {
    pub node: KhepriTreeNode,
}

#[derive(Debug, Serialize)]
pub struct D3TreeNode {
    pub name: String,
    pub path: String,
    pub has_payload: bool,
    pub payload_version: u64,
    pub child_list_version: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<D3TreeNode>,
}

#[derive(Debug, Serialize)]
pub struct D3TreeResponse {
    pub tree: D3TreeNode,
}

pub async fn list_tree(
    State(state): State<AppState>,
    Query(query): Query<TreeQuery>,
) -> ServerResult<Json<TreeListResponse>> {
    let path: Option<Vec<&str>> = query
        .path
        .as_ref()
        .map(|p| p.split('/').filter(|s| !s.is_empty()).collect());

    let tree = get_tree(&state.node, &state.cookie, &state.store_id, path.as_deref()).await?;

    Ok(Json(TreeListResponse {
        total: tree.nodes.len(),
        root: tree.root,
        nodes: tree.nodes,
    }))
}

pub async fn get_tree_node(
    State(state): State<AppState>,
    Path(path): Path<String>,
) -> ServerResult<Json<TreeNodeResponse>> {
    let path_components: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    let node = get_node(
        &state.node,
        &state.cookie,
        &state.store_id,
        &path_components,
    )
    .await?;

    Ok(Json(TreeNodeResponse { node }))
}

fn build_d3_tree_recursive(
    children_map: &HashMap<Vec<String>, Vec<&KhepriTreeNode>>,
    parent_path: &[String],
) -> Vec<D3TreeNode> {
    let Some(children) = children_map.get(parent_path) else {
        return Vec::new();
    };

    let mut result: Vec<D3TreeNode> = children
        .iter()
        .map(|node| {
            let name = node.path.last().cloned().unwrap_or_default();
            let nested_children = build_d3_tree_recursive(children_map, &node.path);

            D3TreeNode {
                name,
                path: node.path_string.clone(),
                has_payload: node.has_payload,
                payload_version: node.payload_version,
                child_list_version: node.child_list_version,
                payload: node.payload.clone(),
                children: nested_children,
            }
        })
        .collect();

    result.sort_by(|a, b| a.name.cmp(&b.name));
    result
}

fn build_d3_tree(nodes: &[KhepriTreeNode]) -> Vec<D3TreeNode> {
    let mut children_map: HashMap<Vec<String>, Vec<&KhepriTreeNode>> = HashMap::new();

    for node in nodes {
        let parent_path = if node.path.is_empty() {
            vec![]
        } else {
            node.path[..node.path.len() - 1].to_vec()
        };
        children_map.entry(parent_path).or_default().push(node);
    }

    build_d3_tree_recursive(&children_map, &[])
}

pub async fn get_d3_tree(State(state): State<AppState>) -> ServerResult<Json<D3TreeResponse>> {
    let nodes = export_tree(&state.node, &state.cookie, &state.store_id).await?;

    let root_children = build_d3_tree(&nodes);

    let tree = D3TreeNode {
        name: "/".to_string(),
        path: "/".to_string(),
        has_payload: false,
        payload_version: 1,
        child_list_version: 1,
        payload: None,
        children: root_children,
    };

    Ok(Json(D3TreeResponse { tree }))
}

pub async fn export_full_tree(
    State(state): State<AppState>,
) -> ServerResult<Json<Vec<KhepriTreeNode>>> {
    let nodes = export_tree(&state.node, &state.cookie, &state.store_id).await?;
    Ok(Json(nodes))
}
