use std::path::PathBuf;

use serde::Serialize;

use crate::{BaiduMode, IndexStatus};

#[derive(Clone, Debug)]
pub struct SourceConfig {
    pub cache_dir: PathBuf,
    pub kaikki_path: Option<PathBuf>,
    pub baidu_mode: BaiduMode,
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceStatus {
    pub kaikki: IndexStatus,
    pub baidu_mode: BaiduMode,
}

