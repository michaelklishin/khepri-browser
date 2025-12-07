use erltf::{erl_atom, erl_int};
use erltf_serde::from_term;
use khepri_lib::{Protection, TableType};

#[test]
fn test_table_type_deserialization_from_atoms() {
    let table_type: TableType = from_term(&erl_atom!("set")).unwrap();
    assert_eq!(table_type, TableType::Set);

    let table_type: TableType = from_term(&erl_atom!("ordered_set")).unwrap();
    assert_eq!(table_type, TableType::OrderedSet);

    let table_type: TableType = from_term(&erl_atom!("bag")).unwrap();
    assert_eq!(table_type, TableType::Bag);

    let table_type: TableType = from_term(&erl_atom!("duplicate_bag")).unwrap();
    assert_eq!(table_type, TableType::DuplicateBag);
}

#[test]
fn test_protection_deserialization_from_atoms() {
    let protection: Protection = from_term(&erl_atom!("public")).unwrap();
    assert_eq!(protection, Protection::Public);

    let protection: Protection = from_term(&erl_atom!("protected")).unwrap();
    assert_eq!(protection, Protection::Protected);

    let protection: Protection = from_term(&erl_atom!("private")).unwrap();
    assert_eq!(protection, Protection::Private);
}

#[test]
fn test_table_type_display() {
    assert_eq!(format!("{}", TableType::Set), "set");
    assert_eq!(format!("{}", TableType::OrderedSet), "ordered_set");
    assert_eq!(format!("{}", TableType::Bag), "bag");
    assert_eq!(format!("{}", TableType::DuplicateBag), "duplicate_bag");
}

#[test]
fn test_protection_display() {
    assert_eq!(format!("{}", Protection::Public), "public");
    assert_eq!(format!("{}", Protection::Protected), "protected");
    assert_eq!(format!("{}", Protection::Private), "private");
}

#[test]
fn test_table_type_deserialization_rejects_invalid_atom() {
    let result: Result<TableType, _> = from_term(&erl_atom!("invalid_type"));
    assert!(result.is_err());
}

#[test]
fn test_protection_deserialization_rejects_invalid_atom() {
    let result: Result<Protection, _> = from_term(&erl_atom!("invalid_protection"));
    assert!(result.is_err());
}

#[test]
fn test_table_type_deserialization_rejects_non_atom() {
    let result: Result<TableType, _> = from_term(&erl_int!(42));
    assert!(result.is_err());
}

#[test]
fn test_protection_deserialization_rejects_non_atom() {
    let result: Result<Protection, _> = from_term(&erl_int!(42));
    assert!(result.is_err());
}

#[test]
fn test_table_type_json_serialization() {
    let info = khepri_lib::EtsTableInfo {
        name: "test_table".to_string(),
        table_type: TableType::OrderedSet,
        size: 100,
        memory_bytes: 4096,
        owner: "<0.123.0>".to_string(),
        protection: Protection::Protected,
    };

    let json = serde_json::to_string(&info).unwrap();
    let deserialized: khepri_lib::EtsTableInfo = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.name, info.name);
    assert_eq!(deserialized.table_type, info.table_type);
    assert_eq!(deserialized.size, info.size);
    assert_eq!(deserialized.memory_bytes, info.memory_bytes);
    assert_eq!(deserialized.owner, info.owner);
    assert_eq!(deserialized.protection, info.protection);
}
