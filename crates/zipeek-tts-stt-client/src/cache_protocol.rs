use serde::{Deserialize, Serialize};

pub const CACHE_PATH: &str = "/v1/tts-cache";
pub const CACHE_CONTENT_TYPE: &str = "application/octet-stream";
pub const MAX_CACHE_REQUEST_BYTES: usize = 32;
pub const MAX_CACHE_STATUS_BYTES: usize = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheAction {
    Status,
    ClearMemory,
    ClearAll,
}

impl CacheAction {
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Self::Status => b"status",
            Self::ClearMemory => b"clear-memory",
            Self::ClearAll => b"clear-all",
        }
    }
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        match bytes {
            b"status" => Some(Self::Status),
            b"clear-memory" => Some(Self::ClearMemory),
            b"clear-all" => Some(Self::ClearAll),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheFailure {
    Disabled,
    Unavailable,
    Busy,
    Unsupported,
    Failed,
}

impl CacheFailure {
    pub fn from_http(status: u16) -> Option<Self> {
        match status {
            200 => None,
            429 => Some(Self::Busy),
            404 | 405 | 501 => Some(Self::Unsupported),
            _ => Some(Self::Failed),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskCacheStatus {
    pub directory: String,
    pub entries: u32,
    pub bytes: u64,
    pub max_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheStatus {
    pub memory_entries: u32,
    pub memory_bytes: u64,
    pub disk: Option<DiskCacheStatus>,
}

impl CacheStatus {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_CACHE_STATUS_BYTES {
            return None;
        }
        let (status, rest) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        (rest.is_empty()
            && status.memory_entries <= 20
            && status.memory_bytes <= 32 * 1024 * 1024
            && status.disk.as_ref().is_none_or(|disk| {
                !disk.directory.is_empty()
                    && disk.directory.len() <= 8192
                    && disk.max_bytes > 0
                    && disk.max_bytes <= 16 * 1024 * 1024 * 1024
            }))
        .then_some(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_http_failures_are_distinct() {
        assert_eq!(CacheFailure::from_http(200), None);
        assert_eq!(CacheFailure::from_http(429), Some(CacheFailure::Busy));
        assert_eq!(
            CacheFailure::from_http(404),
            Some(CacheFailure::Unsupported)
        );
        assert_eq!(CacheFailure::from_http(500), Some(CacheFailure::Failed));
    }
    #[test]
    fn exact_actions_and_bounded_status() {
        assert_eq!(
            CacheAction::parse(CacheAction::ClearAll.bytes()),
            Some(CacheAction::ClearAll)
        );
        assert!(CacheAction::parse(b"../../audio").is_none());
        let status = CacheStatus {
            memory_entries: 1,
            memory_bytes: 42,
            disk: None,
        };
        let mut bytes = postcard::to_allocvec(&status).unwrap();
        assert_eq!(CacheStatus::decode(&bytes), Some(status));
        bytes.push(0);
        assert!(CacheStatus::decode(&bytes).is_none());
    }
}
