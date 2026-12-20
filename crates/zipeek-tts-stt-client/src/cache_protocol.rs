use serde::{Deserialize, Serialize};

pub const CACHE_PATH: &str = "/v1/tts-cache";
pub const CACHE_AUDIO_PATH: &str = "/v1/tts-cache/audio";
pub const CACHE_PAGE_PATH: &str = "/v1/tts-cache/page";
pub const CACHE_PAGE_SIZE: usize = 8;
pub const MAX_CACHE_PAGE_REQUEST_BYTES: usize = 1024;
pub const MAX_CACHE_AUDIO_BYTES: usize = 8 * 1024 * 1024;
pub const CACHE_CONTENT_TYPE: &str = "application/octet-stream";
pub const MAX_CACHE_REQUEST_BYTES: usize = 32;
pub const MAX_CACHE_STATUS_BYTES: usize = 65_536;

pub fn valid_cache_digest(bytes: &[u8]) -> bool {
    bytes.len() == 64 && bytes.iter().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheAction {
    Status,
    RetryPersistence,
    ClearMemory,
    ClearAll,
}

impl CacheAction {
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Self::Status => b"status",
            Self::RetryPersistence => b"retry-persistence",
            Self::ClearMemory => b"clear-memory",
            Self::ClearAll => b"clear-all",
        }
    }
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        match bytes {
            b"status" => Some(Self::Status),
            b"retry-persistence" => Some(Self::RetryPersistence),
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
    pub recovery_entries: u32,
    pub bytes: u64,
    pub max_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PersistenceState {
    Pending,
    Persisted,
    Failed(String),
    Disabled(String),
    Missing,
    Recovery(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheEntry {
    pub key: String,
    pub text: String,
    pub backend: String,
    pub duration_ms: Option<u64>,
    pub duration_outlier: bool,
    pub bytes: u64,
    pub persistence: PersistenceState,
    pub filename: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheStatus {
    pub memory_entries: u32,
    pub memory_bytes: u64,
    pub disk: Option<DiskCacheStatus>,
    pub disk_issue: Option<String>,
    pub recent: Vec<CacheEntry>,
}

impl CacheStatus {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_CACHE_STATUS_BYTES {
            return None;
        }
        let (status, rest) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        (rest.is_empty()
            && status.memory_entries <= 20
            && status.recent.len() == status.memory_entries as usize
            && status.memory_bytes <= 32 * 1024 * 1024
            && status.disk.as_ref().is_none_or(|disk| {
                disk.recovery_entries <= disk.entries
                    && !disk.directory.is_empty()
                    && disk.directory.len() <= 8192
                    && disk.max_bytes > 0
                    && disk.max_bytes <= 16 * 1024 * 1024 * 1024
            }))
        .then_some(status)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePageRequest {
    pub page: u32,
    pub query: String,
}

impl CachePageRequest {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_CACHE_PAGE_REQUEST_BYTES { return None; }
        let (request, rest) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        (rest.is_empty() && request.query.chars().count() <= 160).then_some(request)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePage {
    pub page: u32,
    pub total: u32,
    pub entries: Vec<CacheEntry>,
}

impl CachePage {
    pub fn from_entries(request: CachePageRequest, mut entries: Vec<CacheEntry>) -> Self {
        let query = request.query.trim().to_lowercase();
        entries.retain(|entry| query.is_empty()
            || entry.text.to_lowercase().contains(&query)
            || entry.backend.contains(&query)
            || entry.key.contains(&query));
        let total = entries.len();
        let pages = total.div_ceil(CACHE_PAGE_SIZE);
        let page = (request.page as usize).min(pages.saturating_sub(1));
        Self {
            page: page as u32,
            total: total as u32,
            entries: entries.into_iter().skip(page * CACHE_PAGE_SIZE).take(CACHE_PAGE_SIZE).collect(),
        }
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_CACHE_STATUS_BYTES { return None; }
        let (page, rest) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        let total = page.total as usize;
        let index = page.page as usize;
        (rest.is_empty() && total <= 4116
            && index <= total.div_ceil(CACHE_PAGE_SIZE).saturating_sub(1)
            && page.entries.len() == total.saturating_sub(index * CACHE_PAGE_SIZE).min(CACHE_PAGE_SIZE)
            && page.entries.iter().all(|entry| valid_cache_digest(entry.key.as_bytes())))
            .then_some(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_pages_are_bounded_searchable_and_clamped() {
        let entries: Vec<_> = (0..19).map(|index| CacheEntry {
            key: format!("{index:064x}"),
            text: if index == 17 { "家常".into() } else { format!("Recording {index}") },
            backend: "qwen".into(), duration_ms: None, duration_outlier: false,
            bytes: 10, persistence: PersistenceState::Persisted, filename: format!("{index}.flac"),
        }).collect();
        let request = CachePageRequest { page: u32::MAX, query: String::new() };
        let page = CachePage::from_entries(request, entries.clone());
        assert_eq!((page.page, page.total, page.entries.len()), (2, 19, 3));
        assert_eq!(CachePage::decode(&postcard::to_allocvec(&page).unwrap()), Some(page));
        let request = CachePageRequest { page: 5, query: "家常".into() };
        assert_eq!(CachePageRequest::decode(&postcard::to_allocvec(&request).unwrap()), Some(request.clone()));
        let page = CachePage::from_entries(request, entries);
        assert_eq!((page.page, page.total, page.entries.len()), (0, 1, 1));
    }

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
        assert_eq!(CacheAction::parse(b"retry-persistence"), Some(CacheAction::RetryPersistence));
        assert!(valid_cache_digest(&[b'a'; 64]));
        assert!(!valid_cache_digest(&[b'/'; 64]));
        let status = CacheStatus {
            memory_entries: 0,
            memory_bytes: 0,
            disk: None,
            disk_issue: None,
            recent: Vec::new(),
        };
        let mut bytes = postcard::to_allocvec(&status).unwrap();
        assert_eq!(CacheStatus::decode(&bytes), Some(status));
        bytes.push(0);
        assert!(CacheStatus::decode(&bytes).is_none());
    }
}
