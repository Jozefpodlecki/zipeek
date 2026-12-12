use std::{env, fs::{self, DirBuilder}, io::{Error, Result}, path::PathBuf, process, sync::atomic::{AtomicU64, Ordering}};
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use super::{CertificateDirectory, ClientTls, ServerTls};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct TlsFixture {
    pub server: ServerTls,
    pub client: ClientTls,
    root: PathBuf,
}

impl TlsFixture {
    pub fn new() -> Result<Self> {
        let root = env::temp_dir().join(format!("zipeek-tls-fixture-{}-{}", process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&root)?;
        let directory = CertificateDirectory::isolated(&root);
        let result = (|| {
            directory.prepare().map_err(|error| Error::other(error.to_string()))?;
            Ok(Self { server: ServerTls::from_directory(&directory)?, client: ClientTls::from_directory(&directory)?, root: root.clone() })
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&root);
        }
        result
    }
}

impl Drop for TlsFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
