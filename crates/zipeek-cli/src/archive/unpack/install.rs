use tokio::fs;
use std::{
    error::Error as StdError,
    path::{Path, PathBuf},
};

use super::super::{paths::SourceFiles, Result};

pub(super) fn protected_generated_asset(relative: &Path) -> bool {
    relative == Path::new("crates/zipeek-web/index.web.html")
        || relative == Path::new("crates/zipeek-web/index.desktop.html")
        || (relative.starts_with("crates/zipeek-web/static")
            && !relative.starts_with("crates/zipeek-web/static/courses")
            && !relative.starts_with("crates/zipeek-web/static/brand")
            && !relative.starts_with("crates/zipeek-web/static/practice"))
}

pub(super) async fn restore(root: &Path, stage: &Path, archive: &Path) -> Result<()> {
    let rollback_area = root.join("target/zipeek-unpack/rollback");
    if fs::try_exists(&rollback_area).await? {
        return Err(format!(
            "Previous source installation needs manual recovery from {}",
            rollback_area.display()
        )
        .into());
    }
    let backup = rollback_area.as_path();
    let mut managed = vec![
        "docs".to_owned(),
        "scripts".to_owned(),
        "crates/zipeek-web/scripts".to_owned(),
        "crates/zipeek-web/static/courses".to_owned(),
        "crates/zipeek-web/static/practice".to_owned(),
        "crates/zipeek-web/static/brand".to_owned(),
    ];
    for base in [root.join("crates"), stage.join("crates")] {
        if !fs::try_exists(&base).await? {
            continue;
        }
        let mut entries = fs::read_dir(base).await?;
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                for directory in ["src", "js", "tests"] {
                    managed.push(format!("crates/{name}/{directory}"));
                }
            }
        }
    }
    managed.sort();
    managed.dedup();
    for relative in &managed {
        let source = stage.join(relative);
        if fs::try_exists(&source).await? && !fs::metadata(&source).await?.is_dir() {
            return Err(format!(
                "Archive contains a file where a source directory is required: {relative}"
            )
            .into());
        }
    }
    fs::create_dir_all(backup).await?;
    let mut replaced_directories = Vec::new();
    let mut copied_files = Vec::new();
    let installation = async {
        for relative in &managed {
            let source = stage.join(relative);
            let dest = root.join(relative);
            let had_original = fs::try_exists(&dest).await?;
            if had_original {
                let saved = backup.join(relative);
                fs::create_dir_all(saved.parent().ok_or("invalid backup path")?).await?;
                fs::rename(&dest, saved).await?;
            }
            replaced_directories.push((relative.clone(), had_original));
            if fs::try_exists(&source).await? {
                fs::create_dir_all(dest.parent().ok_or("invalid target path")?).await?;
                fs::rename(source, dest).await?;
            }
        }

        let mut files = SourceFiles::new(stage);
        while let Some(file) = files.next_file().await? {
            install_source_file(root, stage, &backup, &file, &mut copied_files).await?;
        }
        Ok::<(), Box<dyn StdError + Send + Sync>>(())
    }
    .await;
    if let Err(error) = installation {
        let recovery = rollback(root, backup, &copied_files, &replaced_directories).await;
        if let Err(recovery_error) = recovery {
            return Err(format!(
                "Installation failed: {error}; rollback failed: {recovery_error}. Recovery files retained at {}",
                backup.display()
            )
            .into());
        }
        fs::remove_dir_all(backup).await?;
        return Err(format!("Installation failed and was rolled back: {error}").into());
    }
    fs::remove_dir_all(backup).await?;
    println!("Unpacked archive: {}", archive.display());
    Ok(())
}

async fn install_source_file(
    root: &Path,
    stage: &Path,
    backup: &Path,
    file: &Path,
    installed: &mut Vec<(PathBuf, bool)>,
) -> Result<()> {
    let relative = file.strip_prefix(stage)?.to_owned();
    if protected_generated_asset(&relative) {
        return Ok(());
    }
    let destination = root.join(&relative);
    let had_original = fs::try_exists(&destination).await?;
    if had_original {
        let saved = backup.join(&relative);
        fs::create_dir_all(saved.parent().ok_or("invalid backup path")?).await?;
        fs::rename(&destination, saved).await?;
    }
    installed.push((relative, had_original));
    fs::create_dir_all(destination.parent().ok_or("invalid target path")?).await?;
    fs::rename(file, destination).await?;
    Ok(())
}

pub(super) async fn rollback(
    root: &Path,
    backup: &Path,
    copied_files: &[(PathBuf, bool)],
    replaced_directories: &[(String, bool)],
) -> Result<()> {
    for (relative, had_original) in copied_files.iter().rev() {
        let destination = root.join(relative);
        if fs::try_exists(&destination).await? {
            fs::remove_file(&destination).await?;
        }
        if *had_original {
            fs::rename(backup.join(relative), destination).await?;
        }
    }
    for (relative, had_original) in replaced_directories.iter().rev() {
        let destination = root.join(relative);
        if fs::try_exists(&destination).await? {
            fs::remove_dir_all(&destination).await?;
        }
        if *had_original {
            fs::create_dir_all(destination.parent().ok_or("invalid restore path")?).await?;
            fs::rename(backup.join(relative), destination).await?;
        }
    }
    Ok(())
}

