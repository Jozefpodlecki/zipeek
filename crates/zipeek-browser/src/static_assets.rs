use crate::document::{AssetPath, BrowserDocument, BrowserDocumentError, InvalidAssetPath};
use crate::http::{
    BrowserHttpClient, CachePolicy, HttpError, HttpUrl, RequestCancellation, ResponseLimit,
};
use std::{error::Error, fmt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetError {
    Path(InvalidAssetPath),
    Document(BrowserDocumentError),
    Transport(HttpError),
}

impl fmt::Display for AssetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(error) => error.fmt(formatter),
            Self::Document(error) => error.fmt(formatter),
            Self::Transport(error) => error.fmt(formatter),
        }
    }
}

impl Error for AssetError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Path(error) => Some(error),
            Self::Document(error) => Some(error),
            Self::Transport(error) => Some(error),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StaticAssetClient {
    http: BrowserHttpClient,
    document: BrowserDocument,
}

impl StaticAssetClient {
    pub fn new(http: BrowserHttpClient, document: BrowserDocument) -> Self {
        Self { http, document }
    }

    pub fn resolve(&self, path: &AssetPath) -> Result<HttpUrl, AssetError> {
        self.document
            .asset_url(path)
            .map_err(AssetError::Document)?
            .parse()
            .map_err(AssetError::Transport)
    }

    pub async fn text(
        &self,
        path: &AssetPath,
        cache: CachePolicy,
        limit: ResponseLimit,
        cancellation: &RequestCancellation,
    ) -> Result<String, AssetError> {
        let url = self.resolve(path)?;
        self.http
            .get_text(&url, cache, limit, cancellation)
            .await
            .map_err(AssetError::Transport)
    }
}
