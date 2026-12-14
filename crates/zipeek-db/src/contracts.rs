use serde::{Deserialize, Serialize};

/// One interactive dictionary workflow, shared by all its constituent SQL queries.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryRequestIdentity {
    pub scope: String,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryStopReason {
    Superseded,
    Cancelled,
    QueueDeadlineExceeded,
    ExecutionDeadlineExceeded,
}

impl QueryStopReason {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Superseded => "superseded",
            Self::Cancelled => "cancelled",
            Self::QueueDeadlineExceeded => "queue_deadline_exceeded",
            Self::ExecutionDeadlineExceeded => "execution_deadline_exceeded",
        }
    }
}

pub const MAX_LEARNING_SNAPSHOT_BYTES: u64 = 64 * 1024 * 1024;

pub fn validate_learning_snapshot_size(size: u64) -> Result<(), String> {
    if size == 0 || size > MAX_LEARNING_SNAPSHOT_BYTES {
        return Err("Learning database snapshot must be between 1 byte and 64 MiB".into());
    }
    Ok(())
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[test]
    fn snapshot_size_is_bounded() {
        assert!(validate_learning_snapshot_size(0).is_err());
        assert!(validate_learning_snapshot_size(1).is_ok());
        assert!(validate_learning_snapshot_size(MAX_LEARNING_SNAPSHOT_BYTES).is_ok());
        assert!(validate_learning_snapshot_size(MAX_LEARNING_SNAPSHOT_BYTES + 1).is_err());
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseStorageInfo {
    pub path: String,
    pub exists: bool,
    pub size_bytes: Option<u64>,
    pub wal_size_bytes: Option<u64>,
    pub writable: bool,
    pub modified_unix_seconds: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DictionaryDownload {
    pub url: String,
    pub filename: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct NativeFtsExtension {
    pub path: String,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DatabaseInfo {
    pub engine: String,
    pub native_engine: String,
    pub storage_compatibility: String,
    pub row_count: u32,
    pub download: Option<DictionaryDownload>,
    pub native_fts: Option<NativeFtsExtension>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct HistoryRow {
    pub session_id: String,
    pub evidence: String,
}
