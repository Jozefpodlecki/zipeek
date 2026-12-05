use crate::error::Result;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct CandidateDirectory(PathBuf);

impl CandidateDirectory {
    pub fn latest(root: &Path) -> Result<Self> {
        let workflow = root
            .join(crate::cli::DATABASE_WORKFLOW_ROOT)
            .canonicalize()?;
        let pointer = workflow.join("latest.json");
        if fs::symlink_metadata(&pointer)?.file_type().is_symlink() {
            return Err("Dictionary latest pointer must not be a symlink".into());
        }
        let selection: Value = serde_json::from_reader(fs::File::open(pointer)?)?;
        let relative = selection["directory"]
            .as_str()
            .ok_or("Dictionary latest pointer has no directory")?;
        let candidate = root.join(relative).canonicalize()?;
        if !candidate.starts_with(workflow.join("generated")) || !candidate.is_dir() {
            return Err("Dictionary candidate must be inside target/db-workflow/generated".into());
        }
        Ok(Self(candidate))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}
