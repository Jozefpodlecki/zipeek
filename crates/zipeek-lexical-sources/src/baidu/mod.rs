mod cache;
mod client;
mod dto;
mod projection;
mod settings;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::env::{self, VarError};

pub use client::BaiduSource;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaiduMode {
    Disabled,
    CacheOnly,
    #[default]
    RemoteEphemeral,
    RemoteCached,
}

impl BaiduMode {
    pub fn from_env() -> Self {
        match env::var("ZIPEEK_BAIDU_HANYU_MODE").as_deref() {
            Ok("disabled") => Self::Disabled,
            Ok("cache_only") => Self::CacheOnly,
            Ok("remote_cached") => Self::RemoteCached,
            Ok("remote_ephemeral") | Err(VarError::NotPresent) => Self::RemoteEphemeral,
            _ => Self::Disabled,
        }
    }
}
