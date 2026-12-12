use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

use clap::ValueEnum;
use flate2::{Compression, write::GzEncoder};
use serde_json::json;
use tar::{Builder, EntryType, Header};

use crate::{error::Result, integrity::hash_file};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum ServiceKind {
    Ai,
    Image,
    Speech,
}

impl ServiceKind {
    fn name(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Image => "image",
            Self::Speech => "speech",
        }
    }

    fn binary(self) -> &'static str {
        match self {
            Self::Ai => "zipeek-ai-server",
            Self::Image => "zipeek-image-server",
            Self::Speech => "zipeek-tts-stt",
        }
    }
}

fn append<R: Read>(
    archive: &mut Builder<GzEncoder<File>>,
    name: &str,
    mode: u32,
    size: u64,
    contents: R,
) -> Result<()> {
    let mut header = Header::new_gnu();
    header.set_entry_type(EntryType::Regular);
    header.set_size(size);
    header.set_mode(mode);
    header.set_mtime(0);
    header.set_cksum();
    archive.append_data(&mut header, name, contents)?;
    Ok(())
}

fn append_file(
    archive: &mut Builder<GzEncoder<File>>,
    name: &str,
    mode: u32,
    path: &Path,
) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(format!("Invalid service package input: {}", path.display()).into());
    }
    append(archive, name, mode, metadata.len(), File::open(path)?)
}

pub fn package(
    root: &Path,
    service: ServiceKind,
    version: &str,
    target: &str,
    revision: &str,
    executable: &Path,
) -> Result<()> {
    if version.is_empty()
        || version.len() > 80
        || !version.as_bytes()[0].is_ascii_digit()
        || !version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        return Err("Invalid service release version".into());
    }
    if revision.len() != 40 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("A full source Git commit SHA is required".into());
    }
    let extension = match target {
        "x86_64-pc-windows-msvc" => ".exe",
        "x86_64-unknown-linux-gnu" => "",
        _ => return Err("Unsupported service package target".into()),
    };
    let binary = format!("{}{extension}", service.binary());
    if executable.file_name().and_then(|name| name.to_str()) != Some(binary.as_str()) {
        return Err(format!("Expected service executable {binary}").into());
    }
    if !fs::symlink_metadata(executable)?.is_file() {
        return Err("Service executable must be a regular file".into());
    }
    let (size, digest) = hash_file(executable)?;
    if size == 0 {
        return Err("Service executable is empty".into());
    }
    let manifest = serde_json::to_vec_pretty(&json!({
        "format_version": 1,
        "candidate": true,
        "service": service.name(),
        "version": version,
        "target": target,
        "backend": "cuda",
        "source_revision": revision,
        "executable": binary,
        "size_bytes": size,
        "sha256": digest,
        "external_runtime_required": true,
    }))?;
    let output = root.join("target/service-packages");
    fs::create_dir_all(&output)?;
    let name = format!("{}-v{version}-{target}-cuda.tar.gz", service.binary());
    let destination = output.join(&name);
    let checksum = output.join(format!("{name}.sha256"));
    if destination.try_exists()? || checksum.try_exists()? {
        return Err(
            "Service candidate already exists; use a fresh release staging directory".into(),
        );
    }
    let temporary = output.join(format!("{name}.part"));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = (|| -> Result<()> {
        let mut archive = Builder::new(GzEncoder::new(file, Compression::fast()));
        append_file(&mut archive, &binary, 0o755, executable)?;
        append_file(&mut archive, "LICENSE", 0o644, &root.join("LICENSE"))?;
        append_file(
            &mut archive,
            "COMMERCIAL-LICENSING.md",
            0o644,
            &root.join("COMMERCIAL-LICENSING.md"),
        )?;
        append(
            &mut archive,
            "service.manifest.json",
            0o644,
            manifest.len() as u64,
            manifest.as_slice(),
        )?;
        archive.into_inner()?.finish()?.sync_all()?;
        if hash_file(executable)? != (size, digest) {
            return Err("Service executable changed during packaging".into());
        }
        let (_, archive_digest) = hash_file(&temporary)?;
        fs::hard_link(&temporary, &destination)?;
        let mut checksum_file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&checksum)?;
        writeln!(checksum_file, "{archive_digest}  {name}")?;
        checksum_file.sync_all()?;
        println!(
            "Prepared service release candidate: {}",
            destination.display()
        );
        Ok(())
    })();
    let cleanup = fs::remove_file(&temporary);
    result?;
    cleanup?;
    Ok(())
}
