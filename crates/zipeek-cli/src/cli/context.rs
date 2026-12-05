use std::{
    io,
    path::{Path, PathBuf},
};

pub const WEB_ROOT: &str = "crates/zipeek-web";
pub const STATIC_ROOT: &str = "crates/zipeek-web/static";
pub const DATABASE_WORKFLOW_ROOT: &str = "target/db-workflow";
pub const NATIVE_DUCKDB_ROOT: &str = "target/native/duckdb";

pub struct Workspace(PathBuf);

impl Workspace {
    pub fn locate() -> io::Result<Self> {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .map(Self)
    }

    pub fn root(&self) -> &Path {
        &self.0
    }
    pub fn target(&self) -> PathBuf {
        self.0.join("target")
    }
}
