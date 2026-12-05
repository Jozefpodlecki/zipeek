use std::{
    error::Error as StdError,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tokio::fs;

use super::super::{
    Result,
    paths::{STATIC_ROOT, SourceFiles, protected_generated_asset},
};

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
    ];
    if stage.join("crates/zipeek-web/styles").is_dir() {
        managed.push("crates/zipeek-web/styles".to_owned());
    }
    let staged_static = stage.join(STATIC_ROOT);
    if fs::try_exists(&staged_static).await? {
        let mut entries = fs::read_dir(&staged_static).await?;
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name();
            let relative = Path::new(STATIC_ROOT).join(&name);
            if entry.file_type().await?.is_dir()
                && !contains_generated_asset(root, &relative).await?
                && !contains_generated_asset(stage, &relative).await?
            {
                managed.push(
                    relative
                        .to_str()
                        .ok_or("Invalid UTF-8 asset path")?
                        .to_owned(),
                );
            }
        }
    }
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

async fn contains_generated_asset(root: &Path, relative: &Path) -> Result<bool> {
    let mut pending = vec![relative.to_owned()];
    while let Some(path) = pending.pop() {
        if protected_generated_asset(&path) {
            return Ok(true);
        }
        let absolute = root.join(&path);
        let metadata = match fs::symlink_metadata(&absolute).await {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        if metadata.is_dir() {
            let mut entries = fs::read_dir(absolute).await?;
            while let Some(entry) = entries.next_entry().await? {
                pending.push(path.join(entry.file_name()));
            }
        }
    }
    Ok(false)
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
