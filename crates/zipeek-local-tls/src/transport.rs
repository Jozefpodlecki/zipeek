use std::{
    fmt::Display,
    fs,
    io::{Error, ErrorKind, Read, Result, Write},
    net::{SocketAddr, TcpStream},
    sync::{Arc, Mutex, TryLockError},
    time::{Duration, Instant},
};

use axum::serve::Listener;
use rcgen::KeyPair;
use rustls::{
    ClientConfig, ClientConnection, RootCertStore,
    ServerConfig, ServerConnection, StreamOwned,
    crypto::aws_lc_rs::default_provider,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName},
};
use tokio::{net::{TcpListener, TcpStream as AsyncTcpStream}, task::JoinSet, time::{sleep, timeout}};
use tokio_rustls::{TlsAcceptor, TlsConnector, client::TlsStream as ClientStream, server::TlsStream};

use super::CertificateDirectory;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_PENDING_HANDSHAKES: usize = 32;

fn tls_error(error: impl Display) -> Error {
    Error::other(format!("Local service TLS: {error}"))
}

pub struct DeadlineSocket {
    socket: TcpStream,
    deadline: Instant,
}

impl DeadlineSocket {
    pub fn new(socket: TcpStream, deadline: Instant) -> Self {
        Self { socket, deadline }
    }

    fn remaining(&self) -> Result<Duration> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            Err(Error::new(ErrorKind::TimedOut, "Local service request deadline exceeded"))
        } else {
            Ok(remaining)
        }
    }
}

impl Read for DeadlineSocket {
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize> {
        self.socket.set_read_timeout(Some(self.remaining()?))?;
        self.socket.read(bytes)
    }
}

impl Write for DeadlineSocket {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        self.socket.write(bytes)
    }

    fn flush(&mut self) -> Result<()> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        self.socket.flush()
    }
}

pub type BlockingClientStream = StreamOwned<ClientConnection, DeadlineSocket>;

static LOCAL_CLIENT: Mutex<Option<(Vec<u8>, ClientTls)>> = Mutex::new(None);

#[derive(Clone)]
pub struct ClientTls(Arc<ClientConfig>);

impl ClientTls {
    pub fn local_until(deadline: Instant) -> Result<Self> {
        let directory = CertificateDirectory::services().map_err(tls_error)?;
        let der = directory.client_ca_until(deadline).map_err(|error| {
            match error.downcast::<Error>() {
                Ok(error) => *error,
                Err(error) => tls_error(error),
            }
        })?;
        if Instant::now() >= deadline {
            return Err(Error::new(ErrorKind::TimedOut, "Local TLS configuration deadline exceeded"));
        }
        let mut cache = match LOCAL_CLIENT.try_lock() {
            Ok(cache) => cache,
            Err(TryLockError::WouldBlock) => return Self::from_ca(der),
            Err(TryLockError::Poisoned(error)) => return Err(tls_error(error)),
        };
        if let Some((cached_der, client)) = cache.as_ref() {
            if cached_der == &der {
                return Ok(client.clone());
            }
        }
        let client = Self::from_ca(der.clone())?;
        *cache = Some((der, client.clone()));
        Ok(client)
    }

    pub fn from_directory(directory: &CertificateDirectory) -> Result<Self> {
        Self::from_ca(directory.client_ca().map_err(tls_error)?)
    }

    fn from_ca(der: Vec<u8>) -> Result<Self> {
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from(der))
            .map_err(tls_error)?;
        let config = ClientConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions().map_err(tls_error)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(Self(Arc::new(config)))
    }

    pub fn wrap_until(&self, socket: TcpStream, deadline: Instant) -> Result<BlockingClientStream> {
        if !socket.peer_addr()?.ip().is_loopback() {
            return Err(Error::new(ErrorKind::InvalidInput, "Local TLS requires a loopback peer"));
        }
        let name = ServerName::try_from("localhost").map_err(tls_error)?;
        let mut connection = ClientConnection::new(self.0.clone(), name).map_err(tls_error)?;
        let mut socket = DeadlineSocket::new(socket, deadline.min(Instant::now() + HANDSHAKE_TIMEOUT));
        while connection.is_handshaking() {
            connection.complete_io(&mut socket)?;
        }
        socket.deadline = deadline;
        Ok(StreamOwned::new(connection, socket))
    }

    pub async fn connect(&self, address: SocketAddr) -> Result<ClientStream<AsyncTcpStream>> {
        if !address.ip().is_loopback() {
            return Err(Error::new(ErrorKind::InvalidInput, "Local TLS requires a loopback peer"));
        }
        let name = ServerName::try_from("localhost").map_err(tls_error)?;
        timeout(HANDSHAKE_TIMEOUT, async {
            let socket = AsyncTcpStream::connect(address).await?;
            TlsConnector::from(self.0.clone()).connect(name, socket).await
        }).await.map_err(|_| Error::new(ErrorKind::TimedOut, "Local TLS handshake timed out"))?
    }
}

#[derive(Clone)]
pub struct ServerTls(Arc<ServerConfig>);

impl ServerTls {
    pub fn local() -> Result<Self> {
        Self::from_directory(&CertificateDirectory::services().map_err(tls_error)?)
    }

    pub fn from_directory(directory: &CertificateDirectory) -> Result<Self> {
        directory.with_prepared(|| {
            let certificate = CertificateDer::from(directory.server_der()?);
            let key = KeyPair::from_pem(&fs::read_to_string(directory.server_key())?)?;
            let config = ServerConfig::builder_with_provider(Arc::new(default_provider()))
                .with_safe_default_protocol_versions()?
                .with_no_client_auth()
                .with_single_cert(vec![certificate], PrivatePkcs8KeyDer::from(key.serialize_der()).into())?;
            Ok(Self(Arc::new(config)))
        }).map_err(tls_error)
    }

    pub fn listener(&self, listener: TcpListener) -> Result<TlsListener> {
        if !listener.local_addr()?.ip().is_loopback() {
            return Err(Error::new(ErrorKind::InvalidInput, "Local TLS listener must bind to loopback"));
        }
        Ok(TlsListener {
            listener,
            acceptor: TlsAcceptor::from(self.0.clone()),
            pending: JoinSet::new(),
            rejected: 0,
            last_report: Instant::now(),
        })
    }

    pub fn wrap(&self, socket: TcpStream) -> Result<StreamOwned<ServerConnection, TcpStream>> {
        if !socket.peer_addr()?.ip().is_loopback() {
            return Err(Error::new(ErrorKind::InvalidInput, "Local TLS requires a loopback peer"));
        }
        let connection = ServerConnection::new(self.0.clone()).map_err(tls_error)?;
        Ok(StreamOwned::new(connection, socket))
    }
}

pub struct TlsListener {
    listener: TcpListener,
    acceptor: TlsAcceptor,
    pending: JoinSet<Option<(TlsStream<AsyncTcpStream>, SocketAddr)>>,
    rejected: u64,
    last_report: Instant,
}

impl Listener for TlsListener {
    type Io = TlsStream<AsyncTcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            tokio::select! {
                accepted = self.listener.accept(), if self.pending.len() < MAX_PENDING_HANDSHAKES => {
                    match accepted {
                        Ok((socket, address)) => {
                            let acceptor = self.acceptor.clone();
                            self.pending.spawn(async move {
                                match timeout(HANDSHAKE_TIMEOUT, acceptor.accept(socket)).await {
                                    Ok(Ok(stream)) => Some((stream, address)),
                                    _ => None,
                                }
                            });
                        }
                        Err(_) => sleep(Duration::from_millis(100)).await,
                    }
                }
                completed = self.pending.join_next(), if !self.pending.is_empty() => {
                    match completed {
                        Some(Ok(Some(connection))) => return connection,
                        Some(_) => {
                            self.rejected = self.rejected.saturating_add(1);
                            if self.last_report.elapsed() >= Duration::from_secs(30) {
                                eprintln!("Local service TLS rejected {} handshakes", self.rejected);
                                self.rejected = 0;
                                self.last_report = Instant::now();
                            }
                        }
                        None => {}
                    }
                }
            }
        }
    }

    fn local_addr(&self) -> Result<Self::Addr> {
        self.listener.local_addr()
    }
}

#[cfg(test)]
mod tests {
    use super::DeadlineSocket;
    use std::{io::{ErrorKind, Read, Write}, net::{TcpListener, TcpStream}, time::Instant};

    #[test]
    fn expired_deadline_rejects_reads_and_writes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let socket = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (_peer, _) = listener.accept().unwrap();
        let mut socket = DeadlineSocket::new(socket, Instant::now());
        assert_eq!(socket.read(&mut [0; 1]).unwrap_err().kind(), ErrorKind::TimedOut);
        assert_eq!(socket.write(b"x").unwrap_err().kind(), ErrorKind::TimedOut);
    }
}
