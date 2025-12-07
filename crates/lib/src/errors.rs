use std::result::Result as StdResult;
use thiserror::Error;

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("Node error: {0}")]
    Node(#[from] edp_node::Error),

    #[error("Term conversion error: {0}")]
    TermConversion(#[from] erltf::errors::TermConversionError),

    #[error("Deserialization error: {0}")]
    Deserialization(#[from] erltf_serde::Error),

    #[error("Cookie not found: {0}")]
    CookieNotFound(String),

    #[error("Invalid regex pattern: {0}")]
    InvalidPattern(String),

    #[error("Store not found: {0}")]
    StoreNotFound(String),

    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("Projection not found: {0}")]
    ProjectionNotFound(String),

    #[error("Unexpected response format: {0}")]
    UnexpectedResponse(String),
}

pub type Result<T, E = Error> = StdResult<T, E>;
