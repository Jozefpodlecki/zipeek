use std::{
    env,
    fs::{self, DirBuilder},
    io::{Error, Result},
    path::{Path, PathBuf},
    process,
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

#[cfg(test)]
use std::sync::Arc;

#[cfg(test)]
use rustls::{
    ClientConfig, ClientConnection, ServerConfig, ServerConnection, pki_types::ServerName,
};

use super::{CertificateDirectory, ClientTls, ServerTls};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) struct TemporaryCertificateDirectory(PathBuf);

impl TemporaryCertificateDirectory {
    pub(super) fn new() -> Result<Self> {
        let root = env::temp_dir().join(format!(
            "zipeek-tls-fixture-{}-{}",
            process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&root)?;
        Ok(Self(root))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryCertificateDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct TlsFixture {
    pub server: ServerTls,
    pub client: ClientTls,
    _root: TemporaryCertificateDirectory,
}

impl TlsFixture {
    pub fn new() -> Result<Self> {
        let root = TemporaryCertificateDirectory::new()?;
        let directory = CertificateDirectory::isolated(root.path());
        directory.prepare().map_err(Error::other)?;
        Ok(Self {
            server: ServerTls::from_directory(&directory)?,
            client: ClientTls::from_directory(&directory)?,
            _root: root,
        })
    }
}

#[cfg(test)]
pub(super) fn handshake(
    client: Arc<ClientConfig>,
    name: ServerName<'static>,
    server: Arc<ServerConfig>,
) -> Result<()> {
    let mut client = ClientConnection::new(client, name).map_err(Error::other)?;
    let mut server = ServerConnection::new(server).map_err(Error::other)?;
    for _ in 0..16 {
        let mut bytes = Vec::new();
        client.write_tls(&mut bytes)?;
        let mut remaining = bytes.as_slice();
        while !remaining.is_empty() {
            if server.read_tls(&mut remaining)? == 0 {
                return Err(Error::other("TLS fixture server made no progress"));
            }
            server.process_new_packets().map_err(Error::other)?;
        }
        bytes.clear();
        server.write_tls(&mut bytes)?;
        let mut remaining = bytes.as_slice();
        while !remaining.is_empty() {
            if client.read_tls(&mut remaining)? == 0 {
                return Err(Error::other("TLS fixture client made no progress"));
            }
            client.process_new_packets().map_err(Error::other)?;
        }
        if !client.is_handshaking() && !server.is_handshaking() {
            return Ok(());
        }
    }
    Err(Error::other("TLS fixture handshake did not complete"))
}
