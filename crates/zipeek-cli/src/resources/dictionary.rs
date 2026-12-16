use crate::database::check_dictionary_schema;
use crate::refinement::RefineArgs;
use crate::refinement::run as run_refinement;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use async_zip::tokio::read::seek::ZipFileReader;
use clap::Subcommand;
use reqwest::Client;
use serde::Deserialize;
use tokio::{
    fs::File,
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, copy},
};
use tokio_util::compat::FuturesAsyncReadCompatExt;
use zipeek_assets::hsk_source;

use super::hanzi::{self, HanziCommand};
use crate::{error::Result, integrity::hash_file};

const DATA: &str = "crates/zipeek-db-gen/data";
const CEDICT: &str = "cedict_ts.u8";
const CEDICT_URL: &str = "https://cc-cedict.org/editor/editor_export_cedict.php?c=zip&v=2";
const KAIKKI: &str = "kaikki.org-dictionary-Chinese-words.jsonl";
const KAIKKI_URL: &str =
    "https://kaikki.org/dictionary/Chinese/kaikki.org-dictionary-Chinese.jsonl";
const CEDICT_LIMIT: u64 = 64 * 1024 * 1024;
const KAIKKI_LIMIT: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Debug, Subcommand)]
pub enum DictionaryCommand {
    Refine(RefineArgs),
    /// Inspect the physical dictionary schema in read-only mode.
    Check {
        #[arg(long, value_name = "FILE")]
        dictionary: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    Prepare {
        #[arg(long, conflicts_with = "reference_only")]
        required_only: bool,
        #[arg(long)]
        reference_only: bool,
    },

    Cedict,

    Kaikki,

    Hsk,

    Unicode,
}

#[derive(Deserialize)]
struct Metadata {
    source_snapshots: Vec<Snapshot>,
}

#[derive(Deserialize)]
struct Snapshot {
    filename: String,
    sha256: String,
}

fn expected_cedict(root: &Path) -> Result<String> {
    let metadata: Metadata = serde_json::from_slice(&fs::read(
        root.join("crates/zipeek-data-compiler/data/metadata.json"),
    )?)?;
    metadata
        .source_snapshots
        .into_iter()
        .find(|snapshot| snapshot.filename == CEDICT)
        .map(|snapshot| snapshot.sha256)
        .ok_or_else(|| "Missing CC-CEDICT compiler snapshot pin".into())
}

fn prepare_hsk(root: &Path) -> Result<()> {
    hsk_source::prepare(
        &root.join(DATA).join("hsk-complete"),
        &root.join("target/dictionary-sources/hsk"),
    )
}

async fn prepare_reference_inputs(root: &Path) -> Result<()> {
    prepare_hsk(root)?;
    prepare_unicode(root).await?;
    hanzi::run(root, HanziCommand::Prepare)?;
    hanzi::run(root, HanziCommand::PrepareDecompositions { revision: None })?;
    Ok(())
}

async fn prepare_cedict(root: &Path) -> Result<()> {
    prepare_download(
        root,
        CEDICT,
        CEDICT_URL,
        CEDICT_LIMIT,
        Some(expected_cedict(root)?),
    )
    .await
}

async fn prepare_kaikki(root: &Path) -> Result<()> {
    prepare_download(root, KAIKKI, KAIKKI_URL, KAIKKI_LIMIT, None).await
}

pub async fn run(root: &Path, command: DictionaryCommand) -> Result<()> {
    match command {
        DictionaryCommand::Refine(args) => run_refinement(root, args).await,
        DictionaryCommand::Check { dictionary, json } => check_dictionary_schema(root, dictionary, json),
        DictionaryCommand::Prepare {
            required_only,
            reference_only,
        } => {
            prepare_reference_inputs(root).await?;
            if !reference_only {
                prepare_cedict(root).await?;
                if !required_only {
                    prepare_kaikki(root).await?;
                }
            }
            println!(
                "Dictionary source preparation complete; authorised private idiom input must be provisioned separately"
            );
            Ok(())
        }
        DictionaryCommand::Hsk => prepare_hsk(root),
        DictionaryCommand::Unicode => prepare_unicode(root).await,
        DictionaryCommand::Cedict => prepare_cedict(root).await,
        DictionaryCommand::Kaikki => prepare_kaikki(root).await,
    }
}

async fn prepare_download(
    root: &Path,
    name: &str,
    url: &str,
    limit: u64,
    expected: Option<String>,
) -> Result<()> {
    let data = root.join(DATA);
    let destination = data.join(name);
    if destination.try_exists()? {
        if !fs::symlink_metadata(&destination)?.is_file() {
            return Err(
                format!("Not a regular dictionary input: {}", destination.display()).into(),
            );
        }
        let (size, hash) = hash_file(&destination)?;
        if size == 0 || expected.as_ref().is_some_and(|pin| pin != &hash) {
            return Err(format!("Existing input {} does not match its expected snapshot; restore the pinned bytes explicitly (SHA-256 {hash})", destination.display()).into());
        }
        println!("Reusing {} (SHA-256 {hash})", destination.display());
        return Ok(());
    }
    fs::create_dir_all(&data)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let stage = data.join(format!(".dictionary-download-{}-{nonce}", process::id()));
    fs::create_dir(&stage)?;
    let result: Result<()> = async {
        let downloaded = stage.join("download");
        download(url, &downloaded, limit).await?;
        let candidate = stage.join(name);
        if expected.is_some() {
            extract_cedict(&downloaded, &candidate).await?;
        } else {
            fs::rename(&downloaded, &candidate)?;
            validate_jsonl(&candidate).await?;
        }
        let (size, hash) = hash_file(&candidate)?;
        if size == 0 || expected.as_ref().is_some_and(|pin| pin != &hash) {
            return Err(format!("Downloaded {name} SHA-256 {hash} differs from the compiler pin {}; the moving export is not the pinned snapshot. Restore the exact original bytes from a trusted archive; do not update metadata or ordinal identities automatically.", expected.as_deref().unwrap_or("nonempty input")).into());
        }

        fs::hard_link(&candidate, &destination)?;
        println!("Prepared {} ({size} bytes, SHA-256 {hash})", destination.display());
        Ok(())
    }
    .await;
    let cleanup = fs::remove_dir_all(&stage);
    if let Err(error) = result {
        if let Err(cleanup_error) = cleanup {
            tracing::warn!(%cleanup_error, path = %stage.display(), "Could not remove failed dictionary staging directory");
        }
        return Err(error);
    }
    cleanup?;
    Ok(())
}

async fn download(url: &str, path: &Path, limit: u64) -> Result<()> {
    let client = Client::builder()
        .timeout(Duration::from_secs(1800))
        .build()?;
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut output = File::create(path).await?;
    let mut size = 0u64;
    while let Some(chunk) = response.chunk().await? {
        size += chunk.len() as u64;
        if size > limit {
            return Err("Dictionary download exceeds size limit".into());
        }
        output.write_all(&chunk).await?;
    }
    output.sync_all().await?;
    if size == 0 {
        return Err("Empty dictionary download".into());
    }
    Ok(())
}

async fn extract_cedict(archive: &Path, destination: &Path) -> Result<()> {
    let input = BufReader::new(File::open(archive).await?);
    let mut zip = ZipFileReader::with_tokio(input).await?;
    let entries = zip.file().entries();
    if entries.len() > 64 {
        return Err("Too many CC-CEDICT ZIP entries".into());
    }
    let mut selected = None;
    for (index, entry) in entries.iter().enumerate() {
        if entry.filename().as_str()? == CEDICT {
            if selected.replace(index).is_some() || entry.uncompressed_size() > CEDICT_LIMIT {
                return Err("Invalid CC-CEDICT ZIP entry".into());
            }
        }
    }
    let index = selected.ok_or("CC-CEDICT ZIP does not contain cedict_ts.u8")?;
    let mut reader = zip.reader_with_entry(index).await?;
    let mut output = File::create(destination).await?;
    let copied = {
        let mut bounded = (&mut reader).compat().take(CEDICT_LIMIT + 1);
        copy(&mut bounded, &mut output).await?
    };
    if copied > CEDICT_LIMIT
        || copied != reader.entry().uncompressed_size()
        || reader.compute_hash() != reader.entry().crc32()
    {
        return Err("Invalid CC-CEDICT ZIP size or CRC".into());
    }
    output.sync_all().await?;
    Ok(())
}

#[derive(Deserialize)]
struct KaikkiRecord {
    word: String,
    lang_code: String,
}

async fn validate_jsonl(path: &Path) -> Result<()> {
    let mut reader = BufReader::new(File::open(path).await?);
    let mut count = 0u64;
    loop {
        let mut line = Vec::new();
        let size = (&mut reader)
            .take(8 * 1024 * 1024 + 1)
            .read_until(b'\n', &mut line)
            .await?;
        if size == 0 {
            break;
        }
        if size > 8 * 1024 * 1024 {
            return Err("Kaikki record exceeds size limit".into());
        }
        let record: KaikkiRecord = serde_json::from_slice(&line)?;
        if record.word.is_empty() || record.lang_code.is_empty() {
            return Err("Invalid Kaikki record".into());
        }
        count += 1;
    }
    if count == 0 {
        return Err("Empty Kaikki extract".into());
    }
    Ok(())
}

const UNICODE_INPUTS: &[(&str, &str, u64, &str)] = &[
    (
        "CJKRadicals.txt",
        "https://www.unicode.org/Public/17.0.0/ucd/CJKRadicals.txt",
        5491,
        "826f83be25cd18fb8a5015a514704504e1982e840ea14d058bf583e1cc620c83",
    ),
    (
        "Unihan.zip",
        "https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip",
        8518517,
        "f7a48b2b545acfaa77b2d607ae28747404ce02baefee16396c5d2d7a8ef34b5e",
    ),
    (
        "LICENSE.txt",
        "https://www.unicode.org/license.txt",
        1995,
        "e7a93b009565cfce55919a381437ac4db883e9da2126fa28b91d12732bc53d96",
    ),
];

async fn prepare_unicode(root: &Path) -> Result<()> {
    let data = root.join(DATA).join("unicode/17.0.0");
    fs::create_dir_all(&data)?;
    for &(name, url, size, digest) in UNICODE_INPUTS {
        let destination = data.join(name);
        match fs::symlink_metadata(&destination) {
            Ok(metadata) => {
                if !metadata.is_file() || hash_file(&destination)? != (size, digest.to_owned()) {
                    return Err(
                        format!("Invalid pinned Unicode input: {}", destination.display()).into(),
                    );
                }
                continue;
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let stage = data.join(format!(".dictionary-download-{}-{nonce}", process::id()));
        fs::create_dir(&stage)?;
        let candidate = stage.join(name);
        let result: Result<()> = async {
            download(url, &candidate, size).await?;
            if hash_file(&candidate)? != (size, digest.to_owned()) {
                return Err(format!("Unicode checksum mismatch: {name}").into());
            }
            fs::hard_link(&candidate, &destination)?;
            Ok(())
        }
        .await;
        let cleanup = fs::remove_dir_all(&stage);
        result?;
        cleanup?;
        println!("Prepared pinned Unicode input {name}");
    }
    Ok(())
}
