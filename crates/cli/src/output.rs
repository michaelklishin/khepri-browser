use erltf::OwnedTerm;
use humansize::{BINARY, format_size};
use khepri_lib::{EtsTableInfo, KhepriProjectionInfo, KhepriStoreInfo, KhepriTreeNode};
use tabled::settings::object::Columns;
use tabled::settings::style::Style;
use tabled::settings::{Alignment, Modify};
use tabled::{Table, Tabled};

#[derive(Tabled)]
struct TreeNodeRow {
    #[tabled(rename = "Path")]
    path: String,
    #[tabled(rename = "Has Data")]
    has_payload: String,
    #[tabled(rename = "Payload Ver")]
    payload_version: u64,
    #[tabled(rename = "Children Ver")]
    child_list_version: u64,
    #[tabled(rename = "Children")]
    children_count: usize,
}

#[derive(Tabled)]
struct ProjectionRow {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Pattern")]
    pattern: String,
    #[tabled(rename = "ETS Table")]
    ets_table: String,
}

#[derive(Tabled)]
struct ProjectionInfoRow {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Type")]
    table_type: String,
    #[tabled(rename = "Size")]
    size: u64,
    #[tabled(rename = "Memory")]
    memory: String,
    #[tabled(rename = "Owner")]
    owner: String,
    #[tabled(rename = "Protection")]
    protection: String,
}

pub fn print_tree_nodes(nodes: Vec<KhepriTreeNode>) {
    if nodes.is_empty() {
        println!("No nodes found.");
        return;
    }

    let rows: Vec<TreeNodeRow> = nodes
        .into_iter()
        .map(|n| TreeNodeRow {
            path: n.path_string,
            has_payload: if n.has_payload { "✓" } else { "" }.to_string(),
            payload_version: n.payload_version,
            child_list_version: n.child_list_version,
            children_count: n.children.len(),
        })
        .collect();

    let table = Table::new(rows)
        .with(Style::rounded())
        .with(Modify::new(Columns::new(2..=4)).with(Alignment::right()))
        .to_string();

    println!("{}", table);
}

pub fn print_tree_node(node: &KhepriTreeNode) {
    println!("Path: {}", node.path_string);
    println!("Has payload: {}", node.has_payload);
    println!("Payload version: {}", node.payload_version);
    println!("Child list version: {}", node.child_list_version);

    if !node.children.is_empty() {
        println!("Children ({}):", node.children.len());
        for child in &node.children {
            println!("  - {}", child);
        }
    }

    if let Some(ref payload) = node.payload {
        println!("Payload:");
        println!("{}", payload);
    }
}

pub fn print_tree_export_text(nodes: Vec<KhepriTreeNode>) {
    if nodes.is_empty() {
        println!("No nodes found.");
        return;
    }

    for node in nodes {
        println!("{}", node.path_string);
        if let Some(payload) = &node.payload {
            for line in payload.lines() {
                println!("  {}", line);
            }
        }
    }
}

pub fn print_tree_export_json(nodes: Vec<KhepriTreeNode>) {
    match serde_json::to_string_pretty(&nodes) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("Error serializing to JSON: {}", e),
    }
}

pub fn print_projections_list(projections: Vec<KhepriProjectionInfo>) {
    if projections.is_empty() {
        println!("No projections found.");
        return;
    }

    let rows: Vec<ProjectionRow> = projections
        .into_iter()
        .map(|p| ProjectionRow {
            name: p.name,
            pattern: if p.pattern.is_empty() {
                "-".to_string()
            } else {
                p.pattern
            },
            ets_table: p.ets_table,
        })
        .collect();

    let table = Table::new(rows).with(Style::rounded()).to_string();

    println!("{}", table);
}

pub fn print_projection_info(info: &EtsTableInfo) {
    let row = ProjectionInfoRow {
        name: info.name.clone(),
        table_type: info.table_type.to_string(),
        size: info.size,
        memory: format_size(info.memory_bytes, BINARY),
        owner: info.owner.clone(),
        protection: info.protection.to_string(),
    };

    let table = Table::new(vec![row])
        .with(Style::rounded())
        .with(Modify::new(Columns::new(2..=2)).with(Alignment::right()))
        .to_string();

    println!("{}", table);
}

pub fn print_projection_dump(name: &str, entries: Vec<OwnedTerm>) {
    println!("Projection: {}", name);
    println!("Entries: {}", entries.len());
    println!();

    for (i, entry) in entries.iter().enumerate() {
        println!("{}. {}", i + 1, entry);
    }
}

pub fn print_store_info(info: &KhepriStoreInfo) {
    println!("Store ID: {}", info.store_id);

    if let Some(leader) = &info.leader {
        println!("Leader: {}", leader);
    }

    if !info.members.is_empty() {
        println!("Members ({}):", info.members.len());
        for member in &info.members {
            let is_leader = info.leader.as_deref() == Some(member.as_str());
            if is_leader {
                println!("  - {} (leader)", member);
            } else {
                println!("  - {}", member);
            }
        }
    }
}
