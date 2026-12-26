use serde::Serialize;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};
use zipeek_db::contracts::QueryStopReason;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DatabaseError {
    WorkerUnavailable,
    Superseded,
    Cancelled,
    QueueDeadlineExceeded,
    ExecutionDeadlineExceeded,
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
            Self::Superseded => formatter.write_str("Dictionary request superseded"),
            Self::Cancelled => formatter.write_str("Dictionary request cancelled"),
            Self::QueueDeadlineExceeded => {
                formatter.write_str("Dictionary request expired before execution")
            }
            Self::ExecutionDeadlineExceeded => {
                formatter.write_str("Dictionary query exceeded its execution deadline")
            }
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

impl From<QueryStopReason> for DatabaseError {
    fn from(reason: QueryStopReason) -> Self {
        match reason {
            QueryStopReason::Superseded => Self::Superseded,
            QueryStopReason::Cancelled => Self::Cancelled,
            QueryStopReason::QueueDeadlineExceeded => Self::QueueDeadlineExceeded,
            QueryStopReason::ExecutionDeadlineExceeded => Self::ExecutionDeadlineExceeded,
        }
    }
}
