use khepri_lib::{KhepriStoreInfo, KhepriTreeNode};

#[test]
fn test_tree_node_serialization() {
    let node = KhepriTreeNode {
        path: vec!["rabbitmq".to_string(), "vhosts".to_string()],
        path_string: "/rabbitmq/vhosts".to_string(),
        payload_version: 5,
        child_list_version: 3,
        has_payload: true,
        payload: Some("{data: 123}".to_string()),
        children: vec!["default".to_string(), "test".to_string()],
    };

    let json = serde_json::to_string(&node).unwrap();
    let deserialized: KhepriTreeNode = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.path, node.path);
    assert_eq!(deserialized.path_string, node.path_string);
    assert_eq!(deserialized.payload_version, node.payload_version);
    assert_eq!(deserialized.child_list_version, node.child_list_version);
    assert_eq!(deserialized.has_payload, node.has_payload);
    assert_eq!(deserialized.payload, node.payload);
    assert_eq!(deserialized.children, node.children);
}

#[test]
fn test_tree_node_without_payload() {
    let node = KhepriTreeNode {
        path: vec!["rabbitmq".to_string()],
        path_string: "/rabbitmq".to_string(),
        payload_version: 1,
        child_list_version: 1,
        has_payload: false,
        payload: None,
        children: vec!["vhosts".to_string(), "users".to_string()],
    };

    let json = serde_json::to_string(&node).unwrap();
    assert!(json.contains("\"has_payload\":false"));
    assert!(json.contains("\"payload\":null"));
}

#[test]
fn test_store_info_serialization() {
    let info = KhepriStoreInfo {
        store_id: "rabbitmq_metadata".to_string(),
        members: vec!["rabbit@node1".to_string(), "rabbit@node2".to_string()],
        leader: Some("rabbit@node1".to_string()),
    };

    let json = serde_json::to_string(&info).unwrap();
    let deserialized: KhepriStoreInfo = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.store_id, info.store_id);
    assert_eq!(deserialized.members, info.members);
    assert_eq!(deserialized.leader, info.leader);
}

#[test]
fn test_store_info_without_leader() {
    let info = KhepriStoreInfo {
        store_id: "rabbitmq_metadata".to_string(),
        members: vec!["rabbit@node1".to_string()],
        leader: None,
    };

    let json = serde_json::to_string(&info).unwrap();
    assert!(json.contains("\"leader\":null"));
}
