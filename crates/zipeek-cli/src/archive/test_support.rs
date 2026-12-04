use std::{collections::BTreeMap, path::Path};

use async_zip::{
    Compression, ZipEntryBuilder,
    tokio::{read::seek::ZipFileReader, write::ZipFileWriter},
};
use tokio::{
    fs::File,
    io::{AsyncReadExt, BufReader},
};
use tokio_util::compat::FuturesAsyncReadCompatExt;

use super::Result;

pub(crate) async fn create_zip(path: &Path, entries: &[(&str, &[u8])]) -> Result<()> {
    let file = File::create(path).await?;
    let mut writer = ZipFileWriter::with_tokio(file);
    for &(name, bytes) in entries {
        writer
            .write_entry_whole(
                ZipEntryBuilder::new(name.into(), Compression::Deflate),
                bytes,
            )
            .await?;
    }
    writer.close().await?;
    Ok(())
}

pub(crate) async fn read_zip(path: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let input = BufReader::new(File::open(path).await?);
    let mut archive = ZipFileReader::with_tokio(input).await?;
    let mut contents = BTreeMap::new();
    for index in 0..archive.file().entries().len() {
        let entry = &archive.file().entries()[index];
        let name = entry.filename().as_str()?.to_owned();
        let mut reader = archive.reader_with_entry(index).await?;
        let mut bytes = Vec::new();
        (&mut reader).compat().read_to_end(&mut bytes).await?;
        if reader.compute_hash() != reader.entry().crc32() {
            return Err(format!("ZIP fixture has invalid CRC: {name}").into());
        }
        contents.insert(name, bytes);
    }
    Ok(contents)
}
