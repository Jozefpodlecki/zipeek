use std::iter;
use std::{collections::BTreeMap, fs, path::Path};

use super::{
    StrokeSourceError,
    domain::{HanziCharacter, SourceIndex, StrokeRecord},
};
use crate::{
    git_objects::{GitBlobReader, GitObjectCache, GitObjectId},
    inputs::SourceFile,
};

struct StrokeInventory<'a> {
    characters: BTreeMap<HanziCharacter, (&'a SourceFile, GitObjectId)>,
    license: GitObjectId,
}

pub struct StrokeSource {
    pub identity: SourceIndex,
    cache: GitObjectCache,
}

impl StrokeSource {
    pub fn open(path: &Path, bytes: &[u8]) -> Result<Self, StrokeSourceError> {
        let identity: SourceIndex = serde_json::from_slice(bytes)?;
        identity.validate()?;
        let notice = path.with_file_name(&identity.license.path);
        let license = fs::read(&notice).map_err(|source| StrokeSourceError::NoticeRead {
            path: notice,
            source,
        })?;
        if !identity.license.matches(&license) {
            return Err(StrokeSourceError::Checksum {
                path: identity.license.path.clone(),
            });
        }
        let cache = GitObjectCache::new(path);
        Ok(Self { identity, cache })
    }

    fn inventory(&self) -> Result<StrokeInventory<'_>, StrokeSourceError> {
        let mut objects = self
            .cache
            .inventory(&self.identity.revision, &["data", "ARPHICPL.TXT"])?;
        let mut characters = BTreeMap::new();
        for file in &self.identity.files {
            let character = HanziCharacter::from_path(Path::new(&file.path))?;
            let id = objects.remove(&file.path).ok_or_else(|| {
                StrokeSourceError::Invalid(format!("Missing pinned path {}", file.path))
            })?;
            if characters.insert(character, (file, id)).is_some() {
                return Err(StrokeSourceError::Invalid(format!(
                    "Duplicate character {}",
                    character.as_char()
                )));
            }
        }
        let license = objects
            .remove(&self.identity.license.path)
            .ok_or_else(|| StrokeSourceError::Invalid("Missing pinned Arphic licence".into()))?;
        Ok(StrokeInventory {
            characters,
            license,
        })
    }

    fn verify_blob(
        reader: &mut GitBlobReader,
        file: &SourceFile,
        id: &GitObjectId,
    ) -> Result<Vec<u8>, StrokeSourceError> {
        let bytes =
            reader
                .read(id, file.size_bytes)
                .map_err(|source| StrokeSourceError::BlobRead {
                    path: file.path.clone(),
                    source,
                })?;
        if !file.matches(&bytes) {
            return Err(StrokeSourceError::Checksum {
                path: file.path.clone(),
            });
        }
        Ok(bytes)
    }

    fn acquire_inventory(&self) -> Result<StrokeInventory<'_>, StrokeSourceError> {
        tracing::info!(revision = %self.identity.revision, "Acquiring pinned Hanzi Writer objects");
        self.cache
            .initialize(&self.identity.repository, &self.identity.revision)?;
        let inventory = self.inventory()?;
        let mut ids: Vec<_> = inventory
            .characters
            .values()
            .map(|(_, id)| id.clone())
            .collect();
        ids.push(inventory.license.clone());
        let fetched = self.cache.acquire(&ids)?;
        let fetched_characters = inventory
            .characters
            .values()
            .filter(|(_, id)| fetched.contains(id))
            .count();
        tracing::info!(
            cached = inventory.characters.len() - fetched_characters,
            fetched = fetched_characters,
            "Hanzi Writer acquisition complete"
        );
        Ok(inventory)
    }

    pub fn acquire(&self) -> Result<usize, StrokeSourceError> {
        let inventory = self.acquire_inventory()?;
        let mut reader = self.cache.reader()?;
        Self::verify_blob(&mut reader, &self.identity.license, &inventory.license)?;
        for (file, id) in inventory.characters.values() {
            Self::verify_blob(&mut reader, file, id)?;
        }
        reader.finish()?;
        tracing::info!(
            verified = inventory.characters.len(),
            "Hanzi Writer checksums verified"
        );
        Ok(inventory.characters.len())
    }

    pub fn records(
        &self,
    ) -> Result<impl Iterator<Item = Result<StrokeRecord, StrokeSourceError>> + '_, StrokeSourceError>
    {
        let inventory = self.acquire_inventory()?;
        let mut reader = self.cache.reader()?;
        Self::verify_blob(&mut reader, &self.identity.license, &inventory.license)?;
        let mut reader = Some(reader);
        let mut entries = inventory.characters.into_iter();
        Ok(iter::from_fn(move || {
            if let Some((character, (file, id))) = entries.next() {
                let result = reader
                    .as_mut()
                    .ok_or_else(|| StrokeSourceError::Invalid("Closed stroke reader".into()))
                    .and_then(|reader| Self::verify_blob(reader, file, &id))
                    .and_then(|bytes| StrokeRecord::parse(character, &bytes));
                Some(result)
            } else {
                reader
                    .take()
                    .and_then(|reader| reader.finish().err())
                    .map(|error| Err(error.into()))
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::error::Error as ErrorError;

    use std::{
        io::Write,
        process::{Command, Stdio},
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::*;

    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn records_acquire_cold_cache_and_reuse_it_without_origin() -> Result<(), Box<dyn ErrorError>> {
        let root = env::temp_dir().join(format!(
            "zipeek-stroke-source-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        let result = (|| -> Result<(), Box<dyn ErrorError>> {
            let origin = root.join("origin.git");
            assert!(
                Command::new("git")
                    .current_dir(&root)
                    .args(["init", "--bare", "origin.git"])
                    .output()?
                    .status
                    .success()
            );
            for key in ["uploadpack.allowFilter", "uploadpack.allowAnySHA1InWant"] {
                assert!(
                    Command::new("git")
                        .current_dir(&root)
                        .args(["--git-dir=origin.git", "config", key, "true"])
                        .output()?
                        .status
                        .success()
                );
            }
            let license = b"fixture license\nsecond line\n";
            let geometry = br#"{"strokes":["M 0 0 L 1 1"],"medians":[[[0,0],[1,1]]]}"#;
            let mut child = Command::new("git")
                .current_dir(&root)
                .args(["--git-dir=origin.git", "fast-import", "--quiet"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()?;
            {
                let mut input = child.stdin.take().ok_or("Missing test stdin")?;
                input.write_all(b"commit refs/heads/main\ncommitter Test <test@example.invalid> 946684800 +0000\ndata 4\ntest\n")?;
                for (path, bytes) in [
                    ("ARPHICPL.TXT", license.as_slice()),
                    ("data/人.json", geometry.as_slice()),
                ] {
                    writeln!(input, "M 100644 inline {path}\ndata {}", bytes.len())?;
                    input.write_all(bytes)?;
                    writeln!(input)?;
                }
                writeln!(input)?;
            }
            assert!(child.wait()?.success());
            let output = Command::new("git")
                .current_dir(&root)
                .args(["--git-dir=origin.git", "rev-parse", "refs/heads/main"])
                .output()?;
            assert!(output.status.success());
            let revision = String::from_utf8(output.stdout)?.trim().to_owned();
            let mut source = StrokeSource {
                identity: SourceIndex {
                    repository: origin
                        .to_str()
                        .ok_or("Non-UTF-8 fixture directory")?
                        .to_owned(),
                    revision,
                    files: vec![SourceFile::from_bytes("data/人.json", geometry)],
                    license: SourceFile::from_bytes("ARPHICPL.TXT", license),
                },
                cache: GitObjectCache::new(&root.join("source.json")),
            };
            assert!(!root.join("cache.git").exists());
            let records = source.records()?.collect::<Result<Vec<_>, _>>()?;
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].character.as_char(), '人');
            assert_eq!(records[0].reference.strokes.len(), 1);
            assert!(root.join("cache.git/objects").is_dir());
            assert!(!root.join("data").exists());
            fs::rename(&origin, root.join("offline.git"))?;
            let records = source.records()?.collect::<Result<Vec<_>, _>>()?;
            assert_eq!(records.len(), 1);
            assert_eq!(source.acquire()?, 1);
            source.identity.files[0].sha256 = "0".repeat(64);
            assert!(matches!(
                source.records()?.collect::<Result<Vec<_>, _>>(),
                Err(StrokeSourceError::Checksum { .. })
            ));
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(&root);
        result?;
        cleanup?;
        Ok(())
    }
}
