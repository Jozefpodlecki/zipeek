use crate::git_provider::{GitProvider, PinnedGitSource};
use crate::{
    decompositions::{
        self, CorpusSummary, DATA_FILE, DecompositionSourceIndex, LICENSE_FILE, README_FILE,
        REPOSITORY, SOURCE_NAME,
    },
    inputs::{SourceFile, verify_source_index},
};
use io::Error as IoError;
use io::ErrorKind;
use std::result::Result as StdResult;
use std::{error::Error, fs, io, path::Path};

type Result<T> = StdResult<T, Box<dyn Error + Send + Sync>>;

fn invalid(message: impl Into<String>) -> IoError {
    IoError::new(ErrorKind::InvalidData, message.into())
}

fn acquire(root: &Path, revision: &str) -> Result<[Vec<u8>; 3]> {
    let source = root.join("external/cjk-decomp");
    if !source.exists() {
        GitProvider::checkout(
            &PinnedGitSource {
                repository: REPOSITORY,
                revision,
                sparse_paths: &["/cjk-decomp.txt", "/LICENSE", "/README.md"],
            },
            &source,
        )?;
    }
    Ok([
        GitProvider::read_blob(&source, revision, "cjk-decomp.txt")?,
        GitProvider::read_blob(&source, revision, "LICENSE")?,
        GitProvider::read_blob(&source, revision, "README.md")?,
    ])
}

pub fn prepare(root: &Path, requested_revision: Option<&str>) -> Result<CorpusSummary> {
    let data = root.join("crates/zipeek-db-gen/data");
    let manifest = data.join("MANIFEST.toml");
    let output = data.join(SOURCE_NAME);
    if let Some(file) = verify_source_index(&manifest, SOURCE_NAME)? {
        let index: DecompositionSourceIndex = serde_json::from_slice(file.bytes())?;
        index.validate()?;
        if requested_revision.is_some_and(|revision| revision != index.revision) {
            return Err(
                invalid("Requested revision differs from the pinned decomposition source").into(),
            );
        }
        let entries = [&index.files[0], &index.license, &index.readme];
        let mut missing = false;
        for entry in entries {
            match fs::read(output.join(&entry.path)) {
                Ok(bytes) if entry.matches(&bytes) => (),
                Ok(_) => {
                    return Err(invalid(format!("Pinned checksum mismatch: {}", entry.path)).into());
                }
                Err(error) if error.kind() == ErrorKind::NotFound => missing = true,
                Err(error) => return Err(error.into()),
            }
        }
        if missing {
            let blobs = acquire(root, &index.revision)?;
            for (entry, bytes) in entries.into_iter().zip(&blobs) {
                if !entry.matches(bytes) {
                    return Err(
                        invalid(format!("Upstream checksum mismatch: {}", entry.path)).into(),
                    );
                }
            }
            for (entry, bytes) in entries.into_iter().zip(&blobs) {
                let path = output.join(&entry.path);
                if !path.exists() {
                    fs::write(path, bytes)?;
                }
            }
        }
        return Ok(decompositions::validate_corpus(&fs::read(
            output.join(DATA_FILE),
        )?)?);
    }
    if output.exists() {
        return Err(invalid(
            "Unpinned decomposition directory exists; move it aside before initial acquisition",
        )
        .into());
    }
    let revision = match requested_revision {
        Some(revision) => revision.to_owned(),
        None => GitProvider::resolve_branch(REPOSITORY, "refs/heads/master")?,
    };
    let [corpus, license, readme] = acquire(root, &revision)?;
    let summary = decompositions::validate_corpus(&corpus)?;
    let index = DecompositionSourceIndex::new(revision, &corpus, &license, &readme)?;
    let bytes = serde_json::to_vec_pretty(&index)?;
    let index_file = SourceFile::from_bytes("source.json", &bytes);
    let original = fs::read_to_string(&manifest)?;
    let updated = format!(
        r#"{original}
[[inputs]]
name = "{SOURCE_NAME}"
path = "{SOURCE_NAME}/source.json"
file_index = true
source_release = "cjk-decomp {revision}"
url = "{url}"
size_bytes = {size}
sha256 = "{hash}"
license = "Apache-2.0"
transformation = "Original Git blob bytes; spatial layout projection during import"
notices = ["{SOURCE_NAME}/{LICENSE_FILE}", "{SOURCE_NAME}/{README_FILE}"]

[[notices]]
path = "{SOURCE_NAME}/{LICENSE_FILE}"
sha256 = "{license_hash}"

[[notices]]
path = "{SOURCE_NAME}/{README_FILE}"
sha256 = "{readme_hash}"
"#,
        revision = index.revision,
        url = index.provenance_url(),
        size = index_file.size_bytes,
        hash = index_file.sha256,
        license_hash = index.license.sha256,
        readme_hash = index.readme.sha256
    );
    let stage = data.join(format!(".cjk-decomposition-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = (|| -> Result<()> {
        fs::write(stage.join(DATA_FILE), corpus)?;
        fs::write(stage.join(LICENSE_FILE), license)?;
        fs::write(stage.join(README_FILE), readme)?;
        fs::write(stage.join("source.json"), bytes)?;
        if fs::read_to_string(&manifest)? != original {
            return Err(invalid("Input manifest changed during acquisition").into());
        }
        let manifest_stage = stage.join("MANIFEST.toml");
        fs::write(&manifest_stage, updated)?;
        fs::rename(&stage, &output)?;
        if let Err(error) = fs::rename(output.join("MANIFEST.toml"), &manifest) {
            let _ = fs::rename(&output, &stage);
            return Err(error.into());
        }
        Ok(())
    })();
    if stage.exists() {
        let _ = fs::remove_dir_all(stage);
    }
    result?;
    println!("Pinned CJK Decomposition at {}", index.revision);
    Ok(summary)
}
