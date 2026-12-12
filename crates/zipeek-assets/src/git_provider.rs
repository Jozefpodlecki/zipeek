use io::Error as IoError;
use io::ErrorKind;
use io::Result as IoResult;
use std::{
    fs, io,
    path::Path,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_CHECKOUT: AtomicU64 = AtomicU64::new(0);

pub(crate) struct PinnedGitSource<'a> {
    pub repository: &'a str,
    pub revision: &'a str,
    pub sparse_paths: &'a [&'a str],
}

pub(crate) struct GitProvider;

impl GitProvider {
    pub(crate) fn resolve_branch(repository: &str, branch: &str) -> IoResult<String> {
        let output = Self::execute(None, &["ls-remote", "--exit-code", repository, branch])?;
        let text = String::from_utf8(output.stdout).map_err(IoError::other)?;
        let mut lines = text.lines();
        let (revision, reference) = lines
            .next()
            .and_then(|line| line.split_once('\t'))
            .ok_or_else(|| invalid("Git returned no branch revision"))?;
        if reference != branch || lines.next().is_some() || !is_commit_id(revision) {
            return Err(invalid("Git returned an unexpected branch revision"));
        }
        Ok(revision.to_owned())
    }

    pub(crate) fn checkout(source: &PinnedGitSource<'_>, destination: &Path) -> IoResult<()> {
        if !is_commit_id(source.revision) {
            return Err(invalid("Git checkout requires a full commit ID"));
        }
        if destination.exists() {
            return Err(IoError::new(
                ErrorKind::AlreadyExists,
                format!(
                    "Refusing to replace existing source directory {}",
                    destination.display()
                ),
            ));
        }
        let parent = destination
            .parent()
            .ok_or_else(|| invalid("Git destination has no parent"))?;
        fs::create_dir_all(parent)?;
        let parent = parent.canonicalize()?;
        let name = destination
            .file_name()
            .ok_or_else(|| invalid("Git destination has no name"))?;
        let stage = parent.join(format!(
            ".git-source-{}-{}",
            std::process::id(),
            NEXT_CHECKOUT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&stage)?;
        let result = (|| {
            let checkout = stage.join("checkout");
            Self::execute(
                Some(&stage),
                &[
                    "clone",
                    "--quiet",
                    "--filter=blob:none",
                    "--sparse",
                    "--no-checkout",
                    "--",
                    source.repository,
                    "checkout",
                ],
            )?;
            let mut sparse = vec!["sparse-checkout", "set", "--no-cone", "--"];
            sparse.extend_from_slice(source.sparse_paths);
            Self::execute(Some(&checkout), &sparse)?;
            Self::execute(
                Some(&checkout),
                &["checkout", "--quiet", "--detach", source.revision],
            )?;
            Self::verify_revision(&checkout, source.revision)?;
            if parent.join(name).exists() {
                return Err(IoError::new(
                    ErrorKind::AlreadyExists,
                    "Git destination appeared during checkout",
                ));
            }
            fs::rename(checkout, parent.join(name))
        })();
        if let Err(error) = fs::remove_dir_all(&stage) {
            tracing::warn!(%error, path = %stage.display(), "Could not clean Git checkout staging directory");
        }
        result
    }

    pub(crate) fn verify_revision(directory: &Path, revision: &str) -> IoResult<()> {
        if !is_commit_id(revision) {
            return Err(invalid("Expected a full Git commit ID"));
        }
        let output = Self::execute(Some(directory), &["rev-parse", "--verify", "HEAD"])?;
        let actual = String::from_utf8(output.stdout).map_err(IoError::other)?;
        if !actual.trim().eq_ignore_ascii_case(revision) {
            return Err(invalid(format!(
                "Git revision mismatch in {}: expected {revision}, found {}",
                directory.display(),
                actual.trim()
            )));
        }
        Ok(())
    }

    pub(crate) fn read_blob(directory: &Path, revision: &str, path: &str) -> IoResult<Vec<u8>> {
        Self::verify_revision(directory, revision)?;
        let object = format!("{revision}:{path}");
        Ok(Self::execute(Some(directory), &["show", &object])?.stdout)
    }

    fn execute(directory: Option<&Path>, args: &[&str]) -> IoResult<Output> {
        let mut command = Command::new("git");
        command.args(["-c", "core.autocrlf=false"]);
        command.env("GIT_TERMINAL_PROMPT", "0");
        if let Some(directory) = directory {
            command.current_dir(directory);
        }
        let output = command.args(args).output().map_err(|error| {
            IoError::new(
                error.kind(),
                format!("Could not execute git {}: {error}", args.join(" ")),
            )
        })?;
        if !output.status.success() {
            return Err(IoError::other(format!(
                "Git {} failed ({}): {}",
                args.join(" "),
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(output)
    }
}

pub(crate) fn is_commit_id(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn invalid(message: impl Into<String>) -> IoError {
    IoError::new(ErrorKind::InvalidData, message.into())
}

#[cfg(test)]
mod tests {
    use io::Error as IoError;
    use io::Result as IoResult;
    use std::env;

    use super::*;

    #[test]
    fn rejects_moving_refs_and_option_injection() {
        for revision in ["master", "HEAD", "--force", "aabbcc", ""] {
            assert!(!is_commit_id(revision));
        }
        assert!(is_commit_id("68d10a4b21150cae5e1ebbd223eed289cf32d90c"));
    }

    #[test]
    fn pinned_sparse_checkout_preserves_existing_directory() -> IoResult<()> {
        let root = env::temp_dir().join(format!(
            "zipeek-git-test-{}-{}",
            std::process::id(),
            NEXT_CHECKOUT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        let result = (|| {
            let origin = root.join("origin");
            fs::create_dir(&origin)?;
            GitProvider::execute(Some(&origin), &["init", "--quiet"])?;
            fs::write(origin.join("keep.txt"), b"original\n")?;
            fs::write(origin.join("omit.txt"), b"other\n")?;
            GitProvider::execute(Some(&origin), &["add", "."])?;
            GitProvider::execute(
                Some(&origin),
                &[
                    "-c",
                    "user.name=Zipeek Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "fixture",
                ],
            )?;
            let output = GitProvider::execute(Some(&origin), &["rev-parse", "HEAD"])?;
            let revision = String::from_utf8(output.stdout).map_err(IoError::other)?;
            let repository = origin
                .to_str()
                .ok_or_else(|| invalid("Fixture path is not UTF-8"))?;
            let source = PinnedGitSource {
                repository,
                revision: revision.trim(),
                sparse_paths: &["/keep.txt"],
            };
            let checkout = root.join("checkout");
            GitProvider::checkout(&source, &checkout)?;
            assert_eq!(fs::read(checkout.join("keep.txt"))?, b"original\n");
            assert!(!checkout.join("omit.txt").exists());
            assert_eq!(
                GitProvider::checkout(&source, &checkout)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read(checkout.join("keep.txt"))?, b"original\n");
            Ok(())
        })();
        fs::remove_dir_all(&root)?;
        result
    }
}
