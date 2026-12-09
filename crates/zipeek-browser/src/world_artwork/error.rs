use crate::http::HttpError;
use crate::static_assets::AssetError;
use std::{error::Error, fmt};
use wasm_bindgen::JsValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtworkError {
    Asset(AssetError),
    Transport(HttpError),
    RetryExhausted,
    Structure(&'static str),
    FeatureIdentities,
    Browser {
        operation: &'static str,
        details: String,
    },
}

impl ArtworkError {
    pub fn browser(operation: &'static str, error: JsValue) -> Self {
        Self::Browser {
            operation,
            details: error.as_string().unwrap_or_else(|| format!("{error:?}")),
        }
    }
}

impl fmt::Display for ArtworkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Asset(error) => error.fmt(formatter),
            Self::Transport(error) => error.fmt(formatter),
            Self::RetryExhausted => formatter.write_str("World artwork retry revision exhausted"),
            Self::Structure(reason) => write!(formatter, "Invalid world artwork: {reason}"),
            Self::FeatureIdentities => {
                formatter.write_str("World artwork feature identities differ from inventory")
            }
            Self::Browser { operation, details } => {
                write!(formatter, "Could not {operation}: {details}")
            }
        }
    }
}

impl Error for ArtworkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Asset(error) => Some(error),
            Self::Transport(error) => Some(error),
            _ => None,
        }
    }
}

impl From<AssetError> for ArtworkError {
    fn from(error: AssetError) -> Self {
        match error {
            AssetError::Transport(error) => Self::Transport(error),
            error => Self::Asset(error),
        }
    }
}
