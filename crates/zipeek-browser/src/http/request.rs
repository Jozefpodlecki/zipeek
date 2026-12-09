use super::HttpError;
use std::str::FromStr;
use web_sys::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpUrl(String);

impl FromStr for HttpUrl {
    type Err = HttpError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let url = Url::new(value).map_err(|_| HttpError::InvalidUrl)?;
        if !matches!(url.protocol().as_str(), "http:" | "https:" | "tauri:")
            || !url.username().is_empty()
            || !url.password().is_empty()
            || url.host().is_empty()
        {
            return Err(HttpError::InvalidUrl);
        }
        Ok(Self(url.href()))
    }
}

impl AsRef<str> for HttpUrl {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePolicy {
    Browser,
    Revalidate,
    NoStore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResponseLimit(usize);

impl ResponseLimit {
    pub const fn bytes(bytes: usize) -> Self {
        Self(bytes)
    }

    pub const fn get(self) -> usize {
        self.0
    }
}
