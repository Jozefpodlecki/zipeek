use io::Error as IoError;
use io::Result as IoResult;
use std::str;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitObjectError {
    #[error("Git I/O: {0}")]
    Io(#[from] IoError),
    #[error("Git {operation} failed: {stderr}")]
    Command { operation: String, stderr: String },
    #[error("Invalid Git object protocol: {0}")]
    Protocol(String),
    #[error("Git object cache is missing at {0} after initialization")]
    MissingCache(PathBuf),
    #[error("Missing pinned Git object: {0}")]
    Missing(String),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct GitObjectId(String);

impl GitObjectId {
    pub(crate) fn parse(value: &str) -> Result<Self, GitObjectError> {
        if value.len() != 40 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(GitObjectError::Protocol(format!(
                "Invalid object ID: {value}"
            )));
        }
        Ok(Self(value.to_ascii_lowercase()))
    }
}

pub(crate) struct GitObjectCache(PathBuf);

impl GitObjectCache {
    pub(crate) fn new(index: &Path) -> Self {
        Self(index.with_file_name("cache.git"))
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        command.current_dir(self.0.parent().unwrap_or_else(|| Path::new(".")));
        command.arg("--git-dir=cache.git");
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1");
        command
    }

    fn run(&self, args: &[&str]) -> Result<Vec<u8>, GitObjectError> {
        let output = self.command().args(args).output()?;
        if !output.status.success() {
            return Err(GitObjectError::Command {
                operation: args.join(" "),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }
        Ok(output.stdout)
    }

    pub(crate) fn initialize(
        &self,
        repository: &str,
        revision: &str,
    ) -> Result<(), GitObjectError> {
        let revision = GitObjectId::parse(revision)?;
        if !self.0.exists() {
            let output = Command::new("git")
                .current_dir(self.0.parent().unwrap_or_else(|| Path::new(".")))
                .args(["init", "--bare", "cache.git"])
                .output()?;
            if !output.status.success() {
                return Err(GitObjectError::Command {
                    operation: "init".into(),
                    stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
        }
        if String::from_utf8_lossy(&self.run(&["rev-parse", "--is-bare-repository"])?).trim()
            != "true"
        {
            return Err(GitObjectError::Protocol(
                "Object cache must be a bare repository".into(),
            ));
        }
        self.run(&["config", "remote.origin.url", repository])?;
        self.run(&["config", "remote.origin.promisor", "true"])?;
        self.run(&["config", "remote.origin.partialclonefilter", "blob:none"])?;
        if self
            .run(&["cat-file", "-e", &format!("{}^{{commit}}", revision.0)])
            .is_err()
        {
            self.run(&[
                "fetch",
                "--no-tags",
                "--depth=1",
                "--filter=blob:none",
                "origin",
                &revision.0,
            ])?;
        }
        self.run(&["update-ref", "refs/zipeek/pinned", &revision.0])?;
        Ok(())
    }

    pub(crate) fn inventory(
        &self,
        revision: &str,
        paths: &[&str],
    ) -> Result<BTreeMap<String, GitObjectId>, GitObjectError> {
        if !self.0.is_dir() {
            return Err(GitObjectError::MissingCache(self.0.clone()));
        }
        let revision = GitObjectId::parse(revision)?;
        let mut args = vec!["ls-tree", "-r", "-z", &revision.0, "--"];
        args.extend_from_slice(paths);
        let output = self.run(&args)?;
        let mut objects = BTreeMap::new();
        for entry in output
            .split(|byte| *byte == 0)
            .filter(|entry| !entry.is_empty())
        {
            let entry = str::from_utf8(entry)
                .map_err(|error| GitObjectError::Protocol(error.to_string()))?;
            let (header, path) = entry
                .split_once('\t')
                .ok_or_else(|| GitObjectError::Protocol(entry.into()))?;
            let fields: Vec<_> = header.split_whitespace().collect();
            if let ["100644" | "100755", "blob", id] = fields.as_slice() {
                objects.insert(path.to_owned(), GitObjectId::parse(id)?);
            }
        }
        Ok(objects)
    }

    pub(crate) fn acquire(
        &self,
        ids: &[GitObjectId],
    ) -> Result<BTreeSet<GitObjectId>, GitObjectError> {
        let ids: BTreeSet<_> = ids.iter().collect();
        let mut missing = Vec::new();
        let mut checker = GitBlobReader::spawn(self, true)?;
        for id in &ids {
            if checker.header(id)?.is_none() {
                missing.push(*id);
            }
        }
        checker.finish()?;
        println!(
            "Git objects: {} cached, {} missing",
            ids.len() - missing.len(),
            missing.len()
        );
        for batch in missing.chunks(512) {
            let mut command = self.command();
            command.args([
                "-c",
                "fetch.negotiationAlgorithm=noop",
                "fetch",
                "--no-tags",
                "--no-write-fetch-head",
                "--filter=blob:none",
                "origin",
                "--stdin",
            ]);
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit());
            let mut child = command.spawn()?;
            let result = (|| -> IoResult<()> {
                let mut input = child
                    .stdin
                    .take()
                    .ok_or_else(|| IoError::other("Missing fetch stdin"))?;
                for id in batch {
                    writeln!(input, "{}", id.0)?;
                }
                Ok(())
            })();
            if result.is_err() {
                let _ = child.kill();
            }
            let status = child.wait()?;
            result?;
            if !status.success() {
                return Err(GitObjectError::Command {
                    operation: "fetch blobs".into(),
                    stderr: status.to_string(),
                });
            }
            println!("Git fetched {} objects", batch.len());
        }
        Ok(missing.into_iter().cloned().collect())
    }

    pub(crate) fn reader(&self) -> Result<GitBlobReader, GitObjectError> {
        GitBlobReader::spawn(self, false)
    }
}

pub(crate) struct GitBlobReader {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    finished: bool,
}

impl GitBlobReader {
    fn spawn(cache: &GitObjectCache, check: bool) -> Result<Self, GitObjectError> {
        let mut child = cache
            .command()
            .args(["cat-file", if check { "--batch-check" } else { "--batch" }])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| IoError::other("Missing Git stdin"))?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| IoError::other("Missing Git stdout"))?;
        Ok(Self {
            child,
            input: Some(input),
            output: BufReader::new(output),
            finished: false,
        })
    }

    fn header(&mut self, id: &GitObjectId) -> Result<Option<usize>, GitObjectError> {
        let input = self
            .input
            .as_mut()
            .ok_or_else(|| IoError::other("Closed Git stdin"))?;
        writeln!(input, "{}", id.0)?;
        input.flush()?;
        let mut line = String::new();
        self.output.read_line(&mut line)?;
        let fields: Vec<_> = line.split_whitespace().collect();
        match fields.as_slice() {
            [actual, "missing"] if *actual == id.0.as_str() => Ok(None),
            [actual, "blob", size] if *actual == id.0.as_str() => {
                let size = size
                    .parse::<usize>()
                    .map_err(|_| GitObjectError::Protocol(line.clone()))?;
                Ok(Some(size))
            }
            _ => Err(GitObjectError::Protocol(line)),
        }
    }

    pub(crate) fn read(
        &mut self,
        id: &GitObjectId,
        expected: usize,
    ) -> Result<Vec<u8>, GitObjectError> {
        self.read_blob(id, Some(expected))
    }

    pub(crate) fn read_blob(
        &mut self,
        id: &GitObjectId,
        expected: Option<usize>,
    ) -> Result<Vec<u8>, GitObjectError> {
        self.read_bounded_blob(id, expected, 1024 * 1024)
    }

    pub(crate) fn read_bounded_blob(
        &mut self,
        id: &GitObjectId,
        expected: Option<usize>,
        limit: usize,
    ) -> Result<Vec<u8>, GitObjectError> {
        let size = self
            .header(id)?
            .ok_or_else(|| GitObjectError::Missing(id.0.clone()))?;
        if expected.is_some_and(|expected| size != expected) || size > limit {
            return Err(GitObjectError::Protocol(format!(
                "Unexpected blob size {size}, expected {expected:?}"
            )));
        }
        let mut bytes = vec![0; size];
        self.output.read_exact(&mut bytes)?;
        let mut delimiter = [0];
        self.output.read_exact(&mut delimiter)?;
        if delimiter != [b'\n'] {
            return Err(GitObjectError::Protocol("Missing blob delimiter".into()));
        }
        Ok(bytes)
    }

    pub(crate) fn finish(mut self) -> Result<(), GitObjectError> {
        self.input.take();
        let status = self.child.wait()?;
        self.finished = true;
        if !status.success() {
            return Err(GitObjectError::Command {
                operation: "cat-file".into(),
                stderr: status.to_string(),
            });
        }
        Ok(())
    }
}

impl Drop for GitBlobReader {
    fn drop(&mut self) {
        self.input.take();
        if !self.finished {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::error::Error as ErrorError;

    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn object_ids_reject_non_full_hashes() {
        for value in [
            "HEAD",
            "--all",
            "abcd",
            "gggggggggggggggggggggggggggggggggggggggg",
        ] {
            assert!(GitObjectId::parse(value).is_err());
        }
        assert!(GitObjectId::parse(&"a".repeat(40)).is_ok());
    }

    #[test]
    fn filtered_fetch_batches_missing_objects_and_reuses_cache_offline()
    -> Result<(), Box<dyn ErrorError>> {
        let root = env::temp_dir().join(format!(
            "zipeek-stroke-git-{}-{}",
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
            let mut child = Command::new("git")
                .current_dir(&root)
                .args(["--git-dir=origin.git", "fast-import", "--quiet"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()?;
            child.stdin.take().ok_or("Missing test stdin")?.write_all(b"commit refs/heads/main\ncommitter Test <test@example.invalid> 946684800 +0000\ndata 4\ntest\nM 100644 inline data/a.json\ndata 5\nalpha\nM 100644 inline data/b.json\ndata 4\nbeta\n\n")?;
            assert!(child.wait()?.success());
            let output = Command::new("git")
                .current_dir(&root)
                .args(["--git-dir=origin.git", "rev-parse", "refs/heads/main"])
                .output()?;
            assert!(output.status.success());
            let revision = String::from_utf8(output.stdout)?.trim().to_owned();
            let cache = GitObjectCache::new(&root.join("source.json"));
            cache.initialize(
                origin.to_str().ok_or("Non-UTF-8 fixture directory")?,
                &revision,
            )?;
            let inventory = cache.inventory(&revision, &["data", "ARPHICPL.TXT"])?;
            let ids = [
                inventory["data/a.json"].clone(),
                inventory["data/b.json"].clone(),
            ];
            let mut checker = GitBlobReader::spawn(&cache, true)?;
            assert_eq!(checker.header(&ids[0])?, None);
            assert_eq!(checker.header(&ids[1])?, None);
            checker.finish()?;
            assert_eq!(cache.acquire(&ids)?.len(), 2);
            fs::rename(&origin, root.join("offline.git"))?;
            assert!(cache.acquire(&ids)?.is_empty());
            let mut reader = cache.reader()?;
            assert_eq!(reader.read(&ids[0], 5)?, b"alpha");
            assert_eq!(reader.read(&ids[1], 4)?, b"beta");
            reader.finish()?;
            assert!(!root.join("data").exists());
            assert!(!cache.0.join("index").exists());
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(&root);
        result?;
        cleanup?;
        Ok(())
    }
}
