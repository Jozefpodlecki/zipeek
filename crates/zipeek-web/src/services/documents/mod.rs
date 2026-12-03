mod error;

pub use error::DocumentError;

use gloo::net::http::{Request, Response};
use serde::de::DeserializeOwned;
use web_sys::Url;
use zipeek_docs::{DocumentEntry, SearchIndex, is_safe_path};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentService(String);

impl DocumentService {
    pub fn new(base_url: &str) -> Result<Self, DocumentError> {
        let url = Url::new_with_base("docs/", base_url)
            .map_err(|_| DocumentError::InvalidUrl(base_url.to_owned()))?;
        Ok(Self(url.href()))
    }

    pub fn base_url(&self) -> &str {
        &self.0
    }

    pub async fn load_index(&self) -> Result<Vec<DocumentEntry>, DocumentError> {
        let entries: Vec<DocumentEntry> = self.load_json("index.json").await?;
        Ok(entries.into_iter().filter(|entry| is_safe_path(&entry.path)).collect())
    }

    pub async fn load_document(&self, path: &str) -> Result<String, DocumentError> {
        validate_markdown_path(path)?;
        self.get(path).await?.text().await.map_err(|error| DocumentError::Decode {
            path: path.to_owned(),
            details: error.to_string(),
        })
    }

    pub async fn load_search_index(&self) -> Result<SearchIndex, DocumentError> {
        self.load_json("search.json").await
    }

    async fn load_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, DocumentError> {
        self.get(path).await?.json().await.map_err(|error| DocumentError::Decode {
            path: path.to_owned(),
            details: error.to_string(),
        })
    }

    async fn get(&self, path: &str) -> Result<Response, DocumentError> {
        let relative = format!("./{path}");
        let url = Url::new_with_base(&relative, &self.0)
            .map_err(|_| DocumentError::InvalidUrl(path.to_owned()))?;
        let response = Request::get(&url.href()).send().await.map_err(|error| {
            DocumentError::Request { path: path.to_owned(), details: error.to_string() }
        })?;
        match response.status() {
            200..=299 => Ok(response),
            404 => Err(DocumentError::NotFound(path.to_owned())),
            status => Err(DocumentError::Http { status, path: path.to_owned() }),
        }
    }
}

fn validate_markdown_path(path: &str) -> Result<(), DocumentError> {
    if !is_safe_path(path) || path.contains(':') || !path.ends_with(".md") {
        return Err(DocumentError::InvalidPath(path.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_relative_markdown_paths() {
        assert!(validate_markdown_path("engineering/中文.md").is_ok());
        for path in ["../secret.md", "/absolute.md", "https://host/a.md", "a:b.md", "a%2fb.md", "a.md#x", "index.json"] {
            assert_eq!(validate_markdown_path(path), Err(DocumentError::InvalidPath(path.to_owned())));
        }
    }
}
