#[allow(deprecated)]
mod extract;
mod install;
#[cfg(test)]
mod tests;

use tokio::fs;
use std::path::Path;

use super::Result;
use extract::extract;
use install::restore;

pub async fn unpack(root: &Path, archive: &Path) -> Result<()> {
    let target = root.join("target/zipeek-unpack");
    let stage = target.join("stage");
    let rollback_area = target.join("rollback");
    if fs::try_exists(&rollback_area).await? {
        return Err(format!(
            "Previous source installation needs manual recovery from {}",
            rollback_area.display()
        )
        .into());
    }
    if fs::try_exists(&stage).await? {
        fs::remove_dir_all(&stage).await?;
    }
    fs::create_dir_all(&stage).await?;
    let extraction = extract(archive, &stage).await;
    if let Err(error) = extraction {
        fs::remove_dir_all(&stage).await?;
        return Err(error.into());
    }
    if let Err(error) = validate_source_stage(root, &stage) {
        fs::remove_dir_all(&stage).await?;
        return Err(error);
    }
    let result = restore(root, &stage, archive).await;
    if result.is_err() && fs::try_exists(&rollback_area).await? {
        return result;
    }
    if let Err(error) = fs::remove_dir_all(&stage).await {
        eprintln!("Source install succeeded, but unpack stage cleanup failed: {error}");
    }
    result
}

fn validate_source_stage(root: &Path, stage: &Path) -> Result<()> {
    if !root.join("Cargo.toml").exists() {
        return Ok(());
    }
    for required in [
        "Cargo.toml",
        "Cargo.lock",
        "Makefile.toml",
        "crates/zipeek-cli/Cargo.toml",
        "crates/zipeek-web/Cargo.toml",
    ] {
        if !stage.join(required).is_file() {
            return Err(format!(
                "Archive is not a complete Zipeek source release: missing {required}"
            )
            .into());
        }
    }
    Ok(())
}

