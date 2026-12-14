use crate::shared::ui::{ErrorPresentation, ErrorRecovery};
use zipeek_db::dictionary::DictionarySchemaError;
use zipeek_db::wasm::DbError as BrowserDbError;
use zipeek_services::{ServiceError, TauriError, dictionary::DbError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowseFailure {
    Schema(String),
    Response(String),
    Unavailable(String),
    Query(String),
    QueueTimeout(String),
    ExecutionTimeout(String),
    Blocked(String),
    InvalidRequest(String),
}

impl From<DbError> for BrowseFailure {
    fn from(error: DbError) -> Self {
        let details = error.to_string();
        match error {
            DbError::Schema(DictionarySchemaError::Incompatible { .. }) => Self::Schema(details),
            DbError::Schema(DictionarySchemaError::MissingResult)
            | DbError::Decode(_)
            | DbError::InvalidRow { .. }
            | DbError::Browser(BrowserDbError::Decode(_)) => Self::Response(details),
            DbError::NotReady => Self::Unavailable(details),
            DbError::InvalidRequest(_) => Self::InvalidRequest(details),
            DbError::Native(ServiceError::Native(TauriError::Rejected { kind, .. }))
                if kind == "queue_deadline_exceeded" => Self::QueueTimeout(details),
            DbError::Native(ServiceError::Native(TauriError::Rejected { kind, .. }))
                if kind == "execution_deadline_exceeded" => Self::ExecutionTimeout(details),
            _ => Self::Query(details),
        }
    }
}

impl BrowseFailure {
    pub fn presentation(&self) -> ErrorPresentation {
        let (title, message, code, details, recovery) = match self {
            Self::Schema(details) => (
                "Dictionary update required",
                "The installed dictionary is incompatible with this version of Zipeek. Open diagnostics for more information.",
                "BROWSE_SCHEMA",
                details,
                ErrorRecovery::Diagnostics,
            ),
            Self::Response(details) => (
                "Unable to load dictionary",
                "Dictionary results could not be read. Try again or open diagnostics if the problem persists.",
                "BROWSE_RESPONSE",
                details,
                ErrorRecovery::RetryAndDiagnostics,
            ),
            Self::Unavailable(details) => (
                "Dictionary not ready",
                "Wait for the dictionary to finish loading, then try again.",
                "BROWSE_UNAVAILABLE",
                details,
                ErrorRecovery::Retry,
            ),
            Self::Query(details) => (
                "Unable to load dictionary",
                "The search could not be completed. Try again or open diagnostics.",
                "BROWSE_QUERY",
                details,
                ErrorRecovery::RetryAndDiagnostics,
            ),
            Self::QueueTimeout(details) => (
                "Dictionary busy",
                "The search waited too long to start. Try again or open diagnostics.",
                "BROWSE_QUEUE_TIMEOUT",
                details,
                ErrorRecovery::RetryAndDiagnostics,
            ),
            Self::ExecutionTimeout(details) => (
                "Search timed out",
                "The search exceeded its execution deadline. Try a narrower search or open diagnostics.",
                "BROWSE_EXECUTION_TIMEOUT",
                details,
                ErrorRecovery::RetryAndDiagnostics,
            ),
            Self::InvalidRequest(details) => (
                "Search needs adjustment",
                "Check your search term and filters, then try again.",
                "BROWSE_REQUEST",
                details,
                ErrorRecovery::None,
            ),
            Self::Blocked(details) => (
                "Search unavailable",
                "Adjust your search or filters before trying again.",
                "BROWSE_BLOCKED",
                details,
                ErrorRecovery::None,
            ),
        };
        ErrorPresentation {
            title: title.into(),
            message: message.into(),
            code,
            details: Some(details.clone()),
            recovery,
        }
    }
}
