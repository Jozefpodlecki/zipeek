use std::{
    error::Error,
    fs, io,
    path::{Component, Path},
};

use crate::git_provider::{GitProvider, PinnedGitSource, is_commit_id};
use zipeek_db_gen::strokes::SourceIndex;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub fn prepare_from_upstream(root: &Path, force: bool) -> Result<usize> {
    let output = root.join("crates/zipeek-db-gen/data/hanzi-writer");
    let bytes = fs::read(output.join("source.json"))?;
    let index: SourceIndex = serde_json::from_slice(&bytes)?;
    if index.repository != "https://github.com/chanind/hanzi-writer-data.git"
        || !is_commit_id(&index.revision)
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
        && fs::read(output.join("ARPHICPL.TXT")).is_ok_and(|bytes| index.license.matches(&bytes))
        && index
            .files
            .iter()
            .all(|file| fs::read(output.join(&file.path)).is_ok_and(|bytes| file.matches(&bytes)))
    {
        println!(
            "Original Hanzi Writer source JSON files are verified and ready for database generation."
        );
        return Ok(index.files.len());
    }
    let source = root.join("external/hanzi-writer-data");
    if !source.exists() {
        GitProvider::checkout(
            &PinnedGitSource {
                repository: &index.repository,
                revision: &index.revision,
                sparse_paths: &["/data/", "/ARPHICPL.TXT"],
            },
            &source,
        )?;
    } else if source.join(".git").exists() {
        GitProvider::verify_revision(&source, &index.revision)?;
    }
    fs::create_dir_all(output.join("data"))?;
    for file in &index.files {
        let bytes = fs::read(source.join(&file.path))?;
        if !file.matches(&bytes) {
            return Err(invalid(format!("Pinned source checksum mismatch: {}", file.path)).into());
        }
        let destination = output.join(&file.path);
        let temporary = destination.with_extension("json.tmp");
        fs::write(&temporary, &bytes)?;
        fs::rename(&temporary, destination)?;
    }
    let license = fs::read(source.join("ARPHICPL.TXT"))?;
    if !index.license.matches(&license) {
        return Err(invalid("Pinned Arphic licence checksum mismatch").into());
    }
    fs::write(output.join("ARPHICPL.TXT"), license)?;
    Ok(index.files.len())
}

#[cfg(test)]
mod tests {
    use zipeek_db_gen::inputs::SourceFile;

    #[test]
    fn individual_source_checksums_detect_changed_json() {
        let bytes = br#"{"strokes":[],"medians":[]}"#;
        let file = SourceFile::from_bytes("data/?.json", bytes);
        assert!(file.matches(bytes));
        assert!(!file.matches(br#"{"strokes":["changed"]}"#));
    }
}
