mod error;

pub use error::DocumentError;

use serde::de::DeserializeOwned;
use zipeek_browser::document::AssetPath;
use zipeek_browser::http::{CachePolicy, HttpError, HttpUrl, RequestCancellation, ResponseLimit};
use zipeek_browser::static_assets::{AssetError, StaticAssetClient};
use zipeek_docs::{DocumentEntry, SearchIndex, is_safe_path};

const DOCS_PATH: &str = "docs/";
const DOCUMENT_LIMIT: ResponseLimit = ResponseLimit::bytes(16 * 1024 * 1024);
const INDEX_LIMIT: ResponseLimit = ResponseLimit::bytes(64 * 1024 * 1024);

#[derive(Clone, Debug, PartialEq)]
pub struct DocumentService {
    assets: StaticAssetClient,
    base: HttpUrl,
}

impl DocumentService {
    pub fn new(assets: StaticAssetClient) -> Result<Self, DocumentError> {
        let path: AssetPath = DOCS_PATH
            .parse()
            .map_err(|_| DocumentError::InvalidPath(DOCS_PATH.into()))?;
        let base = assets
            .resolve(&path)
            .map_err(|source| DocumentError::Request {
                path: DOCS_PATH.into(),
                source,
            })?;
        Ok(Self { assets, base })
    }

    pub fn base_url(&self) -> &str {
        self.base.as_ref()
    }

    pub async fn load_index(&self) -> Result<Vec<DocumentEntry>, DocumentError> {
        let entries: Vec<DocumentEntry> = self.load_json("index.json").await?;
        Ok(entries
            .into_iter()
            .filter(|entry| is_safe_path(&entry.path))
            .collect())
    }

    pub async fn load_document(&self, path: &str) -> Result<String, DocumentError> {
        validate_markdown_path(path)?;
        self.get(path, DOCUMENT_LIMIT).await
    }

    pub async fn load_search_index(&self) -> Result<SearchIndex, DocumentError> {
        self.load_json("search.json").await
    }

    async fn load_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, DocumentError> {
        let text = self.get(path, INDEX_LIMIT).await?;
        serde_json::from_str(&text).map_err(|error| DocumentError::Decode {
            path: path.to_owned(),
            details: error.to_string(),
        })
    }

    async fn get(&self, path: &str, limit: ResponseLimit) -> Result<String, DocumentError> {
        let asset: AssetPath = format!("{DOCS_PATH}{path}")
            .parse()
            .map_err(|_| DocumentError::InvalidPath(path.to_owned()))?;
        let cancellation = RequestCancellation::new().map_err(|error| DocumentError::Request {
            path: path.to_owned(),
            source: AssetError::Transport(error),
        })?;
        self.assets
            .text(&asset, CachePolicy::Browser, limit, &cancellation)
            .await
            .map_err(|source| match source {
                AssetError::Transport(HttpError::Status(404)) => {
                    DocumentError::NotFound(path.to_owned())
                }
                AssetError::Transport(HttpError::Status(status)) => DocumentError::Http {
                    status,
                    path: path.to_owned(),
                },
                source => DocumentError::Request {
                    path: path.to_owned(),
                    source,
                },
            })
    }
}

fn validate_markdown_path(path: &str) -> Result<(), DocumentError> {
    if !is_safe_path(path) || path.contains(':') || !path.ends_with(".md") {
        return Err(DocumentError::InvalidPath(path.to_owned()));
    }
    Ok(())
}
