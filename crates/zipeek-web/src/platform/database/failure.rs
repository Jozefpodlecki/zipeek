use std::fmt::{Display, Formatter};

use zipeek_db::dictionary::DictionarySchemaError;
use zipeek_db::wasm::{DbError as BrowserDbError, DictionaryTransportError};

use super::queries::DbError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatabaseFailure {
    Schema(String),
    Download(String),
    Initialization(String),
}

impl From<DbError> for DatabaseFailure {
    fn from(error: DbError) -> Self {
        let details = error.to_string();
        match error {
            DbError::Schema(DictionarySchemaError::Incompatible { .. }) => Self::Schema(details),
            DbError::Browser(BrowserDbError::Transport(DictionaryTransportError::Http(_))) => {
                Self::Download(details)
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
        }
    }
}

impl Display for DatabaseFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Schema(details) | Self::Download(details) | Self::Initialization(details) => {
                formatter.write_str(details)
            }
        }
    }
}
