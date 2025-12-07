use khepri_lib::{KhepriProjectionInfo, KhepriTreeNode, filter_nodes, filter_projections};
use regex::Regex;

fn make_tree_node(path: &[&str]) -> KhepriTreeNode {
    let path_vec: Vec<String> = path.iter().map(|s| s.to_string()).collect();
    let path_string = if path_vec.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", path_vec.join("/"))
    };
    KhepriTreeNode {
        path: path_vec,
        path_string,
        payload_version: 1,
        child_list_version: 1,
        has_payload: false,
        payload: None,
        children: vec![],
    }
}

fn make_projection(name: &str) -> KhepriProjectionInfo {
    KhepriProjectionInfo {
        name: name.to_string(),
        pattern: String::new(),
        ets_table: name.to_string(),
    }
}

#[test]
fn test_filter_nodes_no_pattern() {
    let nodes = vec![
        make_tree_node(&["rabbitmq", "vhosts"]),
        make_tree_node(&["rabbitmq", "users"]),
    ];

    let filtered = filter_nodes(nodes.clone(), None);
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_nodes_with_pattern() {
    let nodes = vec![
        make_tree_node(&["rabbitmq", "vhosts"]),
        make_tree_node(&["rabbitmq", "users"]),
        make_tree_node(&["rabbitmq", "queues"]),
    ];

    let pattern = Regex::new("vhosts|users").unwrap();
    let filtered = filter_nodes(nodes, Some(&pattern));
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_nodes_prefix_pattern() {
    let nodes = vec![
        make_tree_node(&["rabbitmq", "vhosts", "default"]),
        make_tree_node(&["rabbitmq", "vhosts", "test"]),
        make_tree_node(&["rabbitmq", "users"]),
    ];

    let pattern = Regex::new("^/rabbitmq/vhosts").unwrap();
    let filtered = filter_nodes(nodes, Some(&pattern));
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_nodes_empty_input() {
    let nodes: Vec<KhepriTreeNode> = vec![];
    let pattern = Regex::new("test").unwrap();
    let filtered = filter_nodes(nodes, Some(&pattern));
    assert!(filtered.is_empty());
}

#[test]
fn test_filter_projections_no_pattern() {
    let projections = vec![
        make_projection("rabbit_khepri_exchange"),
        make_projection("rabbit_khepri_queue"),
    ];

    let filtered = filter_projections(projections.clone(), None);
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_projections_with_pattern() {
    let projections = vec![
        make_projection("rabbit_khepri_exchange"),
        make_projection("rabbit_khepri_queue"),
        make_projection("rabbit_khepri_vhost"),
    ];

    let pattern = Regex::new("exchange|queue").unwrap();
    let filtered = filter_projections(projections, Some(&pattern));
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_projections_prefix_pattern() {
    let projections = vec![
        make_projection("rabbit_khepri_exchange"),
        make_projection("rabbit_khepri_queue"),
        make_projection("other_table"),
    ];

    let pattern = Regex::new("^rabbit_khepri_").unwrap();
    let filtered = filter_projections(projections, Some(&pattern));
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_projections_empty_input() {
    let projections: Vec<KhepriProjectionInfo> = vec![];
    let pattern = Regex::new("test").unwrap();
    let filtered = filter_projections(projections, Some(&pattern));
    assert!(filtered.is_empty());
}

#[test]
fn test_filter_projections_case_sensitive() {
    let projections = vec![
        make_projection("Rabbit_Khepri_Exchange"),
        make_projection("rabbit_khepri_exchange"),
    ];

    let pattern = Regex::new("^rabbit_").unwrap();
    let filtered = filter_projections(projections, Some(&pattern));
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "rabbit_khepri_exchange");
}
