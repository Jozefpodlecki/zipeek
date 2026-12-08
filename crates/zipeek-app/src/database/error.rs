use std::{error::Error as StdError, fmt::{Display, Formatter, Result as FmtResult}};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DatabaseError {
    WorkerUnavailable,
    TaskFailure(String),
    Operation(String),
}

impl Display for DatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::WorkerUnavailable => formatter.write_str("Native database worker exited"),
            Self::TaskFailure(message) | Self::Operation(message) => formatter.write_str(message),
        }
    }
}

impl StdError for DatabaseError {}

