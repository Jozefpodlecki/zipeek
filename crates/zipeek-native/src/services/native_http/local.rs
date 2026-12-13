use std::{
    io::{Read, Result as IoResult, Write},
    net::SocketAddr,
    time::Instant,
};

#[cfg(feature = "ai")]
use std::{net::TcpStream, time::Duration};
#[cfg(feature = "ai")]
use zipeek_local_tls::DeadlineSocket;
use zipeek_local_tls::{BlockingClientStream, ClientTls};

use super::{HttpError, HttpRequest, HttpResponse, request_with};

pub enum Transport {
    ManagedTls,
    #[cfg(feature = "ai")]
    ExternalHttp,
    #[cfg(all(test, feature = "sidecars"))]
    ConfiguredTls(ClientTls),
}

enum Connection {
    #[cfg(feature = "ai")]
    Plain(DeadlineSocket),
    Tls(Box<BlockingClientStream>),
}

impl Connection {
    fn open(
        transport: Transport,
        address: SocketAddr,
        deadline: Instant,
    ) -> Result<Self, HttpError> {
        let stream = match transport {
            Transport::ManagedTls => {
                let tls = ClientTls::local_until(deadline).map_err(HttpError::Io)?;
                tls.connect_until(address, deadline).map_err(HttpError::Io)?
            }
            #[cfg(all(test, feature = "sidecars"))]
            Transport::ConfiguredTls(tls) => {
                tls.connect_until(address, deadline).map_err(HttpError::Io)?
            }
            #[cfg(feature = "ai")]
            Transport::ExternalHttp => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(HttpError::Timeout);
                }
                let socket =
                    TcpStream::connect_timeout(&address, remaining.min(Duration::from_secs(5)))
                        .map_err(HttpError::Io)?;
                return Ok(Self::Plain(DeadlineSocket::new(socket, deadline)));
            }
        };
        Ok(Self::Tls(Box::new(stream)))
    }
}

impl Read for Connection {
    fn read(&mut self, bytes: &mut [u8]) -> IoResult<usize> {
        match self {
            #[cfg(feature = "ai")]
            Self::Plain(socket) => socket.read(bytes),
            Self::Tls(stream) => stream.read(bytes),
        }
    }
}

impl Write for Connection {
    fn write(&mut self, bytes: &[u8]) -> IoResult<usize> {
        match self {
            #[cfg(feature = "ai")]
            Self::Plain(socket) => socket.write(bytes),
            Self::Tls(stream) => stream.write(bytes),
        }
    }

    fn flush(&mut self) -> IoResult<()> {
        match self {
            #[cfg(feature = "ai")]
            Self::Plain(socket) => socket.flush(),
            Self::Tls(stream) => stream.flush(),
        }
    }
}

pub fn request(
    transport: Transport,
    address: SocketAddr,
    request: HttpRequest<'_>,
) -> Result<HttpResponse, HttpError> {
    let authority = match &transport {
        #[cfg(feature = "ai")]
        Transport::ExternalHttp => address.to_string(),
        _ => format!("localhost:{}", address.port()),
    };
    request_with(&authority, request, |deadline| {
        Connection::open(transport, address, deadline)
    })
}
