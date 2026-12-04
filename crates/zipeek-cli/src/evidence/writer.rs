use std::path::{Path, PathBuf};

use async_zip::{Compression, DeflateOption, ZipEntryBuilder, tokio::write::ZipFileWriter};
use tokio::{
    fs::{self, File},
    io::{AsyncWriteExt, BufReader, BufWriter, copy},
};
use tokio_util::compat::FuturesAsyncWriteCompatExt;

use crate::archive::Result;

pub(super) async fn write_archive(
    source: &Path,
    destination: &Path,
    paths: &[PathBuf],
    recorder: Option<&[u8]>,
    manifest: &[u8],
) -> Result<()> {
    let staging = destination.with_extension("zip.part");
    let result = write_staging(source, &staging, paths, recorder, manifest).await;
    if result.is_err() {
        let _ = fs::remove_file(&staging).await;
    }
    result?;
    fs::rename(&staging, destination).await?;
    Ok(())
}

async fn write_staging(
    source: &Path,
    staging: &Path,
    paths: &[PathBuf],
    recorder: Option<&[u8]>,
    manifest: &[u8],
) -> Result<()> {
    let output = File::create(staging).await?;
    let mut output = BufWriter::with_capacity(256 * 1024, output);
    let mut zip = ZipFileWriter::with_tokio(&mut output);

    for path in paths {
        let name = path
            .strip_prefix(source)?
            .to_string_lossy()
            .replace('\\', "/");
        let mut entry = zip.write_entry_stream(entry(&name)).await?;
        let mut input = BufReader::with_capacity(256 * 1024, File::open(path).await?);
        {
            let mut output = (&mut entry).compat_write();
            copy(&mut input, &mut output).await?;
        }
        entry.close().await?;
    }

    if let Some(recorder) = recorder {
        zip.write_entry_whole(entry("chrome-recorder.json"), recorder)
            .await?;
    }
    zip.write_entry_whole(entry("manifest.json"), manifest)
        .await?;
    zip.close().await?;
    output.flush().await?;
    output.get_ref().sync_all().await?;
    Ok(())
}

fn entry(name: &str) -> ZipEntryBuilder {
    ZipEntryBuilder::new(name.to_owned().into(), Compression::Deflate)
        .deflate_option(DeflateOption::Other(3))
}
