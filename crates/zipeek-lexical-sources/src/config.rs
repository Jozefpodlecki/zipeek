use std::path::PathBuf;

use serde::Serialize;

use crate::IndexStatus;

#[derive(Clone, Debug)]
pub struct SourceConfig {
    pub cache_dir: PathBuf,
    pub kaikki_path: Option<PathBuf>,
    pub taiwan_mandarin_enabled: bool,
    pub shufa_enabled: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceStatus {
    pub kaikki: IndexStatus,
    pub taiwan_mandarin_enabled: bool,
    pub shufa_enabled: bool,
}
