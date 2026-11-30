mod writer;
#[cfg(test)]
mod tests;

use tokio::fs;
use std::path::{Path, PathBuf};

use super::{Result, paths::SourceFiles};
use writer::write_zip;

pub async fn pack(root: &Path, archive: &Path) -> Result<()> {
    if let Some(parent) = archive
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).await?;
    }
    let root = fs::canonicalize(root).await?;
    let archive = absolute_destination(archive).await?;
    let count = write_zip(&root, &archive, SourceFiles::new(&root)).await?;
    let destination = archive;
    println!("Packed {count} source files: {}", destination.display());
    Ok(())
}

async fn absolute_destination(archive: &Path) -> Result<PathBuf> {
    let parent = archive
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = fs::canonicalize(parent).await?;
    let name = archive.file_name().ok_or("Archive path must name a file")?;
    Ok(parent.join(name))
}

