use super::super::{
    error::{ArchiveError, ArchiveResult},
    paths::SourceFiles,
};
use async_zip::{Compression, DeflateOption, ZipEntryBuilder, tokio::write::ZipFileWriter};
use std::{
    path::Path,
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::{
    fs::{self, File, OpenOptions},
    io::{AsyncWriteExt, BufReader, BufWriter, copy},
};
use tokio_util::compat::FuturesAsyncWriteCompatExt;

pub(super) async fn write_zip(
    root: &Path,
    archive: &Path,
    mut files: SourceFiles,
) -> ArchiveResult<usize> {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temp = archive.with_extension(format!("zip.part-{}-{suffix}", id()));
    let result = write_temporary(root, archive, &temp, suffix, &mut files).await;
    if result.is_err() {
        let _ = fs::remove_file(&temp).await;
    }
    result
}

async fn write_temporary(
    root: &Path,
    archive: &Path,
    temp: &Path,
    suffix: u128,
    files: &mut SourceFiles,
) -> ArchiveResult<usize> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp)
        .await?;
    let mut output = BufWriter::with_capacity(256 * 1024, file);
    let mut zip = ZipFileWriter::with_tokio(&mut output);
    let mut count = 0;
    while let Some(path) = files
        .next_file()
        .await
        .map_err(|e| ArchiveError::Invalid(e.to_string()))?
    {
        if path == archive || path == temp {
            continue;
        }
        let method = compression_method(&path);
        let name = path
            .strip_prefix(root)?
            .to_str()
            .ok_or_else(|| {
                ArchiveError::Invalid("Source paths must be valid UTF-8 to be packed".to_owned())
            })?
            .replace('\\', "/");
        let entry =
            ZipEntryBuilder::new(name.into(), method).deflate_option(DeflateOption::Other(3));
        let mut writer = zip.write_entry_stream(entry).await?;
        let mut input = BufReader::with_capacity(256 * 1024, File::open(path).await?);
        {
            let mut output = (&mut writer).compat_write();
            copy(&mut input, &mut output).await?;
        }
        writer.close().await?;
        count += 1;
    }
    zip.close().await?;
    output.flush().await?;
    output.get_ref().sync_all().await?;
    drop(output);
    replace_archive(temp, archive, suffix).await?;
    Ok(count)
}

async fn replace_archive(temp: &Path, archive: &Path, suffix: u128) -> ArchiveResult<()> {
    if !fs::try_exists(archive).await? {
        fs::rename(temp, archive).await?;
        return Ok(());
    }
    let previous = archive.with_extension(format!("zip.previous-{}-{suffix}", id()));
    fs::rename(archive, &previous).await?;
    match fs::rename(temp, archive).await {
        Ok(()) => {
            fs::remove_file(previous).await?;
            Ok(())
        }
        Err(error) => {
            if let Err(recovery) = fs::rename(&previous, archive).await {
                return Err(ArchiveError::Invalid(format!(
                    "Replacing archive failed: {error}; restoring previous archive failed: {recovery}; original retained at {}",
                    previous.display()
                )));
            }
            Err(error.into())
        }
    }
}

pub(super) fn compression_method(file: &Path) -> Compression {
    let extension = file
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "avif" | "gif" | "gz" | "zst" | "br" | "zip" | "pdf"
        | "mp3" | "mp4" | "ogg" | "opus" | "woff2" | "wasm" => Compression::Stored,
        _ => Compression::Deflate,
    }
}
