use std::time::Duration;

use erltf::errors::TermConversionError;
use erltf::types::Atom;
use khepri_lib::Error;

#[test]
fn test_error_from_edp_node_not_connected() {
    let node_error = edp_node::Error::NodeNotConnected("rabbit@localhost".to_string());
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("rabbit@localhost"));
}

#[test]
fn test_error_from_edp_node_call_timeout() {
    let node_error = edp_node::Error::CallTimeout(Duration::from_secs(5));
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("5s"));
}

#[test]
fn test_error_from_edp_node_rpc_timeout() {
    let node_error = edp_node::Error::RpcTimeout(Duration::from_millis(3000));
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("3s"));
}

#[test]
fn test_error_from_edp_node_rpc_cancelled() {
    let node_error = edp_node::Error::RpcCancelled;
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("cancelled"));
}

#[test]
fn test_error_from_edp_node_mailbox_closed() {
    let node_error = edp_node::Error::MailboxClosed;
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("Mailbox closed"));
}

#[test]
fn test_error_from_edp_node_name_not_registered() {
    let node_error = edp_node::Error::NameNotRegistered(Atom::from("my_process"));
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("my_process"));
}

#[test]
fn test_error_from_edp_node_spawn_failed() {
    let node_error = edp_node::Error::SpawnFailed("out of memory".to_string());
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("out of memory"));
}

#[test]
fn test_error_from_edp_node_invalid_message() {
    let node_error = edp_node::Error::InvalidMessage("malformed tuple".to_string());
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("malformed tuple"));
}

#[test]
fn test_error_from_edp_node_not_started() {
    let node_error = edp_node::Error::NodeNotStarted;
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("Node not started"));
}

#[test]
fn test_error_from_edp_node_already_started() {
    let node_error = edp_node::Error::NodeAlreadyStarted;
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("Node already started"));
}

#[test]
fn test_error_from_edp_node_epmd_registration() {
    let node_error = edp_node::Error::EpmdRegistration("port conflict".to_string());
    let error: Error = node_error.into();

    let msg = error.to_string();
    assert!(msg.contains("port conflict"));
}

#[test]
fn test_error_from_term_conversion_wrong_type() {
    let term_error = TermConversionError::WrongType {
        expected: "atom",
        actual: "integer",
    };
    let error: Error = term_error.into();

    let msg = error.to_string();
    assert!(msg.contains("atom"));
    assert!(msg.contains("integer"));
}

#[test]
fn test_error_from_term_conversion_out_of_range() {
    let term_error = TermConversionError::OutOfRange;
    let error: Error = term_error.into();

    let msg = error.to_string();
    assert!(msg.contains("out of range"));
}

#[test]
fn test_error_debug_impl() {
    let node_error = edp_node::Error::NodeNotConnected("rabbit@host".to_string());
    let error: Error = node_error.into();

    let debug = format!("{:?}", error);
    assert!(debug.contains("Node"));
}
