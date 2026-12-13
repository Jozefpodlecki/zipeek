use crate::database;
use std::path::{Component, Path, PathBuf};

use tokio::fs;

use super::Result;

pub(super) fn ignored(name: &str) -> bool {
    name.starts_with("duckdb_temp_")
        || name.starts_with(".dictionary-download-")
        || matches!(
            name,
            ".git"
                | "target"
                | ".tmp"
                | "node_modules"
                | "dist"
                | "dist-desktop"
                | ".desktop-assets"
                | "index.desktop.html"
                | "index.web.html"
                | "kaikki.org-dictionary-Chinese-words.jsonl"
                | "lexical-identities.lock"
                | ".unpack-backups"
                | "__pycache__"
                | ".venv"
                | ".idea"
        )
}

fn excluded_review_directory(root: &Path, path: &Path) -> Result<bool> {
    let relative = path.strip_prefix(root)?;
    Ok(relative == Path::new("assets")
        || relative == Path::new("external/hanzi-writer-data")
        || relative == Path::new("crates/zipeek-db-gen/data/hanzi-writer-source/cache.git")
        || relative == Path::new("crates/zipeek-db-gen/data/hanzi-writer")
        || relative == Path::new("external/cjk-decomp")
        || relative == Path::new("models")
        || relative == Path::new("crates/zipeek-app/binaries")
        || relative == Path::new("crates/zipeek-web/certs")
        || protected_generated_asset(relative))
}

pub(super) use crate::cli::STATIC_ROOT;

pub(super) fn protected_generated_asset(relative: &Path) -> bool {
    if let Ok(android) = relative.strip_prefix("crates/zipeek-app/gen/android") {
        if [".gradle", ".tauri", ".cxx", "build", "app/build", "app/.cxx", "buildSrc/build", "buildSrc/.gradle", "app/src/main/jniLibs", "app/src/main/assets"]
            .iter().any(|directory| android.starts_with(directory))
            || android.file_name().and_then(|name| name.to_str()).is_some_and(|name| {
                matches!(name, "local.properties" | "key.properties" | "keystore.properties")
                    || name.ends_with(".jks") || name.ends_with(".keystore")
            })
        {
            return true;
        }
    }
    if relative == Path::new("crates/zipeek-db-gen/data/unicode/17.0.0/Unihan_IRGSources.txt")
        || relative == Path::new("crates/zipeek-web/index.web.html")
        || relative == Path::new("crates/zipeek-web/index.desktop.html")
    {
        return true;
    }
    let Ok(asset) = relative.strip_prefix(STATIC_ROOT) else {
        return false;
    };
    [
        "vendor",
        "pedagogy-worker",
        "hanzi-strokes",
        "docs",
        "province-quest",
    ]
    .iter()
    .any(|directory| asset.starts_with(directory))
        || ["audio.data", "audio-lookup.json", "notices/audio-cmn.txt"]
            .iter()
            .any(|name| asset == Path::new(name))
        || database::is_dictionary_bundle_path(asset)
        || asset
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_duckdb_file)
}

fn is_duckdb_file(name: &str) -> bool {
    let name = name.to_ascii_lowercase();

    name.ends_with(".duckdb.gz")
        || name.ends_with(".duckdb.zst")
        || name.ends_with(".ddb.gz")
        || name.ends_with(".ddb.zst")
        || name.ends_with(".duckdb")
        || name.ends_with(".duckdb.wal")
        || name.ends_with(".duckdb.tmp")
        || name.ends_with(".ddb")
        || name.ends_with(".ddb.wal")
        || name.ends_with(".ddb.tmp")
}

pub(super) fn safe_relative(name: &str) -> Result<PathBuf> {
    if name.contains('\\')
        || name.contains(':')
        || name.starts_with('/')
        || name
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(format!("invalid archive path: {name}").into());
    }

    let path = Path::new(name);

    if path
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("unsafe archive path: {name}").into());
    }

    Ok(path.to_owned())
}

pub(super) struct SourceFiles {
    root: PathBuf,
    pending: Vec<PathBuf>,
}

impl SourceFiles {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            pending: vec![root.to_owned()],
        }
    }

    pub(super) async fn next_file(&mut self) -> Result<Option<PathBuf>> {
        loop {
            if let Some(path) = self.pending.pop() {
                let name = path
                    .file_name()
                    .ok_or("invalid source path")?
                    .to_string_lossy();
                if path != self.root && (ignored(&name) || is_duckdb_file(&name)) {
                    continue;
                }
                let metadata = fs::symlink_metadata(&path).await?;
                if metadata.file_type().is_symlink() {
                    return Err(format!("symlinks are not supported: {}", path.display()).into());
                }
                if metadata.is_dir() {
                    if !excluded_review_directory(&self.root, &path)? {
                        self.pending.extend(read_children(&path).await?);
                    }
                } else if metadata.is_file() {
                    let relative = path.strip_prefix(&self.root)?;
                    if protected_generated_asset(relative) {
                        continue;
                    }
                    if path.strip_prefix(&self.root)?.components().count() == 1
                        && path.extension().is_some_and(|ext| ext == "zip")
                    {
                        continue;
                    }
                    return Ok(Some(path));
                }
            } else {
                return Ok(None);
            }
        }
    }
}

async fn read_children(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(directory).await?;
    let mut paths = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        paths.push(entry.path());
    }
    paths.sort_by(|a, b| b.cmp(a));
    Ok(paths)
}

#[cfg(test)]
pub(super) async fn collect(root: &Path, _directory: &Path) -> Result<Vec<PathBuf>> {
    let mut walker = SourceFiles::new(root);
    let mut files = Vec::new();
    while let Some(file) = walker.next_file().await? {
        files.push(file);
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;

    #[test]
    fn rejects_unsafe_paths() {
        for bad in [
            "../outside",
            "a/../b",
            "/tmp/outside",
            "C:/outside",
            "a\\b",
            "a//b",
        ] {
            assert!(safe_relative(bad).is_err(), "accepted {bad}");
        }

        assert_eq!(
            safe_relative("crates/zipeek-web/src/main.rs").unwrap(),
            PathBuf::from("crates/zipeek-web/src/main.rs")
        );
    }

    #[test]
    fn excludes_duckdb_files() {
        for name in [
            "dictionary.duckdb",
            "hanzi-20261109-194823.duckdb.gz",
            "dictionary.duckdb.zst",
            "dictionary.ddb.gz",
            "DICTIONARY.DUCKDB.GZ",
            "dictionary.duckdb.wal",
            "dictionary.duckdb.tmp",
            "dictionary.ddb",
            "dictionary.ddb.wal",
            "dictionary.ddb.tmp",
            "DICTIONARY.DUCKDB",
            "data/words.duckdb",
        ] {
            let filename = Path::new(name).file_name().unwrap().to_string_lossy();

            assert!(
                is_duckdb_file(&filename),
                "DuckDB file was not excluded: {name}"
            );
        }
    }

    #[test]
    fn review_exclusions_are_scoped_to_generated_asset_trees() {
        let root = Path::new("repo");
        for excluded in [
            "repo/assets",
            "repo/crates/zipeek-app/binaries",
            "repo/crates/zipeek-web/static/vendor",
            "repo/crates/zipeek-web/static/hanzi-strokes",
            "repo/crates/zipeek-db-gen/data/hanzi-writer-source/cache.git",
            "repo/crates/zipeek-db-gen/data/hanzi-writer",
        ] {
            assert!(excluded_review_directory(root, Path::new(excluded)).unwrap());
        }
        for retained in [
            "repo/crates/zipeek-db-gen/data/hanzi-writer-source",
            "repo/crates/zipeek-web/src/assets",
            "repo/crates/zipeek-web/static",
            "repo/crates/zipeek-web/static/other-generated",
            "repo/crates/zipeek-web/styles",
            "repo/crates/zipeek-web/scripts",
            "repo/crates/zipeek-web/src",
            "repo/crates/zipeek-e2e/public",
            "repo/docs/assets",
        ] {
            assert!(!excluded_review_directory(root, Path::new(retained)).unwrap());
        }
    }

    #[tokio::test]
    async fn collect_skips_hanzi_strokes_but_keeps_other_static_files() -> Result<()> {
        let root = temp_dir().join(format!(
            "zipeek-hanzi-pack-{}-{}",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let strokes = root.join("crates/zipeek-web/static/hanzi-strokes");
        fs::create_dir_all(&strokes).await?;
        fs::write(strokes.join("characters.json"), "{}").await?;
        fs::write(strokes.join("manifest.json"), "{}").await?;
        fs::write(root.join("crates/zipeek-web/static/keep.txt"), "keep").await?;
        let files = collect(&root, &root).await?;
        let relative: Vec<_> = files
            .iter()
            .map(|file| file.strip_prefix(&root).unwrap().to_owned())
            .collect();
        assert_eq!(
            relative,
            vec![PathBuf::from("crates/zipeek-web/static/keep.txt")]
        );
        fs::remove_dir_all(&root).await?;
        Ok(())
    }

    #[test]
    fn preserves_other_database_files() {
        for name in [
            "data.db",
            "data.sqlite",
            "data.sqlite3",
            "database.rs",
            "schema.sql",
            "migration.sql",
            "dictionary.json",
            "dictionary.parquet",
            "database.toml",
            "README.md",
        ] {
            assert!(
                !is_duckdb_file(name),
                "non-DuckDB file was excluded: {name}"
            );
        }
    }
}

#[cfg(test)]
mod stream_tests {
    use super::SourceFiles;
    use std::{
        env::temp_dir,
        path::PathBuf,
        process::id,
        time::{SystemTime, UNIX_EPOCH},
    };
    use tokio::fs;

    #[tokio::test]
    async fn iterator_yields_sorted_paths_without_collecting_whole_tree() -> super::Result<()> {
        let root = temp_dir().join(format!(
            "zipeek-walk-{}-{}",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        fs::create_dir_all(root.join("a/sub")).await?;
        for name in ["z.txt", "a/sub/last.rs", "a/first.rs", "a/second.rs"] {
            fs::write(root.join(name), b"source").await?;
        }
        let mut files = SourceFiles::new(&root);
        let mut actual = Vec::new();
        while let Some(file) = files.next_file().await? {
            actual.push(file.strip_prefix(&root)?.to_owned());
        }
        assert_eq!(
            actual,
            ["a/first.rs", "a/second.rs", "a/sub/last.rs", "z.txt"].map(PathBuf::from)
        );
        fs::remove_dir_all(root).await?;
        Ok(())
    }
}
