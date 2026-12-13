use std::fmt::Result as FmtResult;
use std::fmt::{Display, Formatter};
use zipeek_services::{ServiceError, TauriError};

use zipeek_db::dictionary::DictionarySchemaError;
use zipeek_db::wasm::{DbError as BrowserDbError, DictionaryTransportError};

use zipeek_services::dictionary::DbError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatabaseFailure {
    Schema(String),
    Download(String),
    Initialization(String),
    WalMismatch(String),
    Search(String),
}

impl From<DbError> for DatabaseFailure {
    fn from(error: DbError) -> Self {
        let details = error.to_string();
        match error {
            DbError::Schema(DictionarySchemaError::Incompatible { .. }) => Self::Schema(details),
            DbError::Browser(BrowserDbError::Transport(DictionaryTransportError::Http(_))) => {
                Self::Download(details)
            }
            DbError::SearchUnavailable(_) => Self::Search(details),
            DbError::Native(ServiceError::Native(TauriError::Rejected { kind, .. })) => {
                match kind.as_str() {
                    "extension_unavailable" | "search_unavailable" => Self::Search(details),
                    "schema_mismatch" => Self::Schema(details),
                    "dictionary_wal_mismatch" => Self::WalMismatch(details),
                    _ => Self::Initialization(details),
                }
            }
            _ => Self::Initialization(details),
        }
    }
}

impl DatabaseFailure {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Schema(_) => "Dictionary update required",
            Self::Download(_) => "Dictionary download failed",
            Self::Initialization(_) => "Unable to load dictionary",
            Self::WalMismatch(_) => "Dictionary recovery required",
            Self::Search(_) => "Dictionary search unavailable",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Schema(_) => {
                "The installed dictionary is incompatible with this version of Zipeek. Retry after updating the dictionary."
            }
            Self::Download(_) => {
                "The dictionary could not be downloaded. Check your connection and try again."
            }
            Self::Search(_) => {
                "The dictionary search engine could not be initialized. Try again. If the problem persists, check the technical details or repair the desktop installation."
            }
            Self::WalMismatch(_) => {
                "The dictionary and its write-ahead log (WAL) do not match. Retry first, or remove the rejected WAL and reopen the dictionary. Uncheckpointed dictionary edits may be lost."
            }
            Self::Initialization(_) => {
                "The dictionary could not be opened. Try again. If the problem persists, copy the technical details for troubleshooting."
            }
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Schema(_) => "DICTIONARY_SCHEMA",
            Self::Download(_) => "DICTIONARY_DOWNLOAD",
            Self::Initialization(_) => "DICTIONARY_INIT",
            Self::WalMismatch(_) => "DICTIONARY_WAL_MISMATCH",
            Self::Search(_) => "DICTIONARY_SEARCH_INIT",
        }
    }
}

impl Display for DatabaseFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Schema(details)
            | Self::Download(details)
            | Self::WalMismatch(details)
            | Self::Initialization(details)
            | Self::Search(details) => formatter.write_str(details),
        }
    }
}
