use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogueError {
    #[error("Invalid {subject} identity at catalogue index {index}: {value:?}")]
    InvalidIdentity {
        subject: &'static str,
        index: usize,
        value: String,
    },
    #[error(
        "Dictionary has {available} eligible {subject} items, but the simulator requires {requested}"
    )]
    InsufficientItems {
        subject: &'static str,
        available: usize,
        requested: usize,
    },
    #[error("Simulated {subject} item index {index} is outside the resolved catalogue")]
    UnknownItem { subject: &'static str, index: usize },
    #[error("Simulator catalogue was not fully loaded")]
    Incomplete,
}
