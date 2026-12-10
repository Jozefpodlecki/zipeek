use std::{
    env, fs,
    path::Path,
    process::{Command, id},
    time::{SystemTime, UNIX_EPOCH},
};

use super::{
    install::install_candidate,
    manifest::{MANIFEST, checked_file},
};
use crate::{cli::DATABASE_WORKFLOW_ROOT, error::Result, integrity::hash_file};

pub fn install_approved(root: &Path, run_id: &str, manifest_sha256: &str) -> Result<()> {
    if run_id.is_empty() || !run_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("An approved dictionary artifact run ID is required".into());
    }
    if manifest_sha256.len() != 64
        || !manifest_sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("An exact approved dictionary manifest SHA-256 is required".into());
    }
    let repository = env::var("GITHUB_REPOSITORY")?;
    if repository.is_empty() {
        return Err("GITHUB_REPOSITORY must identify the approved artifact repository".into());
    }
    let generated = root.join(DATABASE_WORKFLOW_ROOT).join("generated");
    fs::create_dir_all(&generated)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let directory = generated.join(format!("release-input-{}-{nonce}", id()));
    fs::create_dir(&directory)?;
    let status = Command::new("gh")
        .current_dir(root)
        .args([
            "run",
            "download",
            run_id,
            "--repo",
            &repository,
            "--name",
            "dictionary-candidate",
            "--dir",
        ])
        .arg(&directory)
        .status()?;
    if !status.success() {
        return Err(format!("Approved dictionary artifact download failed: {status}").into());
    }
    let (_, actual) = hash_file(&checked_file(&directory, MANIFEST)?)?;
    if !actual.eq_ignore_ascii_case(manifest_sha256) {
        return Err("Approved dictionary manifest checksum mismatch".into());
    }
    install_candidate(root, &directory, false)
}
