use serde::Serialize;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DatabaseError {
    WorkerUnavailable,
    TaskFailure(String),
    Operation(String),
    ExtensionUnavailable(String),
    SearchUnavailable(String),
    SchemaMismatch(String),
    DictionaryWalMismatch(String),
}

impl Display for DatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::WorkerUnavailable => formatter.write_str("Native database worker exited"),
            Self::TaskFailure(message)
            | Self::Operation(message)
            | Self::ExtensionUnavailable(message)
            | Self::SearchUnavailable(message)
            | Self::SchemaMismatch(message)
            | Self::DictionaryWalMismatch(message) => formatter.write_str(message),
        }
    }
}

impl StdError for DatabaseError {}

impl From<String> for DatabaseError {
    fn from(message: String) -> Self {
        Self::Operation(message)
    }
}
impl From<&str> for DatabaseError {
    fn from(message: &str) -> Self {
        Self::Operation(message.to_owned())
    }
}
