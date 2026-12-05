use super::{discovery, pack as pack_archive, unpack as unpack_archive};
use crate::{cli::Workspace, error::CliError};
use chrono::Utc;
use std::path::PathBuf;

pub async fn pack(workspace: &Workspace, archive: Option<PathBuf>) -> Result<(), CliError> {
    let archive = archive.unwrap_or_else(|| {
        let timestamp = Utc::now().format("%Y%m%d-%H%M%S");
        workspace.target().join(format!(
            "zipeek-source-{}-{timestamp}.zip",
            env!("CARGO_PKG_VERSION")
        ))
    });
    pack_archive(workspace.root(), &archive)
        .await
        .map_err(|error| CliError::command("pack", error))
}

pub async fn unpack(workspace: &Workspace, archive: Option<PathBuf>) -> Result<(), CliError> {
    let archive = match archive {
        Some(archive) => archive,
        None => discovery::latest_download_release()?,
    };
    println!("Installing source archive: {}", archive.display());
    unpack_archive(workspace.root(), &archive)
        .await
        .map_err(|error| CliError::command("unpack", error))
}
