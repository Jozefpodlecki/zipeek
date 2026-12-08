mod cache;
mod client;
mod dto;
mod projection;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use client::BaiduSource;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaiduMode {
    #[default]
    Disabled,
    CacheOnly,
    RemoteEphemeral,
    RemoteCached,
}

impl BaiduMode {
    pub fn from_env() -> Self {
        fn enabled(name: &str) -> bool {
            matches!(std::env::var(name).as_deref(), Ok("1" | "true"))
        }
        if !enabled("ZIPEEK_BAIDU_HANYU_AUTHORIZED") {
            return Self::Disabled;
        }
        let cache_allowed = enabled("ZIPEEK_BAIDU_HANYU_CACHE_ALLOWED");
        match std::env::var("ZIPEEK_BAIDU_HANYU_MODE").as_deref() {
            Ok("cache_only") if cache_allowed => Self::CacheOnly,
            Ok("remote_ephemeral") => Self::RemoteEphemeral,
            Ok("remote_cached") if cache_allowed => Self::RemoteCached,
            _ => Self::Disabled,
        }
    }
}
