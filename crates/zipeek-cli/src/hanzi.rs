use std::{
    error::Error,
    fs, io,
    path::{Component, Path},
    process::Command,
};

use sha2::{Digest, Sha256};
use zipeek_db_gen::strokes::{SourceFile, SourceIndex};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn run_git(root: &Path, args: &[&str]) -> Result<()> {
    let status = Command::new("git").current_dir(root).args(args).status()?;
    if !status.success() {
        return Err(invalid(format!("Git command failed: git {}", args.join(" "))).into());
    }
    Ok(())
}

fn verified(bytes: &[u8], file: &SourceFile) -> bool {
    let digest: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    bytes.len() == file.size_bytes && digest == file.sha256
}

pub fn prepare_from_upstream(root: &Path, force: bool) -> Result<usize> {
    let output = root.join("crates/zipeek-db-gen/data/hanzi-writer");
    let bytes = fs::read(output.join("source.json"))?;
    let index: SourceIndex = serde_json::from_slice(&bytes)?;
    if index.repository != "https://github.com/chanind/hanzi-writer-data.git"
        || index.revision.len() != 40
        || !index.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        || index.files.is_empty()
        || index.license.path != "ARPHICPL.TXT"
    {
        return Err(invalid("Invalid pinned Hanzi Writer source identity").into());
    }
    for file in &index.files {
        let relative = Path::new(&file.path);
        if relative.components().count() != 2
            || !relative.starts_with("data")
            || !relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
            || relative
                .file_stem()
                .and_then(|name| name.to_str())
                .is_none_or(|name| name.chars().count() != 1)
            || relative
                .extension()
                .is_none_or(|extension| extension != "json")
        {
            return Err(invalid(format!("Invalid indexed character path: {}", file.path)).into());
        }
    }
    if !force
        && fs::read(output.join("ARPHICPL.TXT")).is_ok_and(|bytes| verified(&bytes, &index.license))
        && index
            .files
            .iter()
            .all(|file| fs::read(output.join(&file.path)).is_ok_and(|bytes| verified(&bytes, file)))
    {
        println!(
            "Original Hanzi Writer source JSON files are verified and ready for database generation."
        );
        return Ok(index.files.len());
    }
    let source = root.join("external/hanzi-writer-data");
    if !source.exists() {
        fs::create_dir_all(root.join("external"))?;
        run_git(
            root,
            &[
                "clone",
                "--quiet",
                "--filter=blob:none",
                "--sparse",
                "--no-checkout",
                &index.repository,
                "external/hanzi-writer-data",
            ],
        )?;
        run_git(
            &source,
            &[
                "sparse-checkout",
                "set",
                "--no-cone",
                "--",
                "/data/",
                "/ARPHICPL.TXT",
            ],
        )?;
        run_git(&source, &["checkout", "--quiet", &index.revision])?;
    }
    fs::create_dir_all(output.join("data"))?;
    for file in &index.files {
        let bytes = fs::read(source.join(&file.path))?;
        if !verified(&bytes, file) {
            return Err(invalid(format!("Pinned source checksum mismatch: {}", file.path)).into());
        }
        let destination = output.join(&file.path);
        let temporary = destination.with_extension("json.tmp");
        fs::write(&temporary, &bytes)?;
        fs::rename(&temporary, destination)?;
    }
    let license = fs::read(source.join("ARPHICPL.TXT"))?;
    if !verified(&license, &index.license) {
        return Err(invalid("Pinned Arphic licence checksum mismatch").into());
    }
    fs::write(output.join("ARPHICPL.TXT"), license)?;
    Ok(index.files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn individual_source_checksums_detect_changed_json() {
        let bytes = br#"{"strokes":[],"medians":[]}"#;
        let file = SourceFile {
            path: "data/?.json".into(),
            size_bytes: bytes.len(),
            sha256: Sha256::digest(bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        };
        assert!(verified(bytes, &file));
        assert!(!verified(br#"{"strokes":["changed"]}"#, &file));
    }
}
