use std::{
    error::Error,
    fmt::{Display, Formatter, Result as FmtResult},
    io::{Error as IoError, ErrorKind, Read, Result as IoResult, Write},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use zipeek_local_tls::{BlockingClientStream, ClientTls, DeadlineSocket};

mod framing;
use framing::read_response;

const MAX_HEADERS: usize = 16 * 1024;

#[derive(Debug)]
pub enum HttpError {
    Io(IoError),
    Invalid(String),
    Timeout,
}

impl HttpError {
    pub fn is_timeout(&self) -> bool {
        match self {
            Self::Timeout => true,
            Self::Io(error) => matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock),
            Self::Invalid(_) => false,
        }
    }
}

impl From<&str> for HttpError {
    fn from(detail: &str) -> Self {
        Self::Invalid(detail.to_owned())
    }
}

impl From<String> for HttpError {
    fn from(detail: String) -> Self {
        Self::Invalid(detail)
    }
}

impl Display for HttpError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Io(error) => write!(formatter, "Native HTTP transport: {error}"),
            Self::Invalid(detail) => formatter.write_str(detail),
            Self::Timeout => formatter.write_str("Native service response timed out"),
        }
    }
}

impl Error for HttpError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

pub enum Transport {
    ManagedTls,
    ExternalHttp,
    #[cfg(test)]
    ConfiguredTls(ClientTls),
}

enum Connection {
    Plain(DeadlineSocket),
    Tls(Box<BlockingClientStream>),
}

impl Read for Connection {
    fn read(&mut self, bytes: &mut [u8]) -> IoResult<usize> {
        match self {
            Self::Plain(socket) => socket.read(bytes),
            Self::Tls(stream) => stream.read(bytes),
        }
    }
}

impl Write for Connection {
    fn write(&mut self, bytes: &[u8]) -> IoResult<usize> {
        match self {
            Self::Plain(socket) => socket.write(bytes),
            Self::Tls(stream) => stream.write(bytes),
        }
    }

    fn flush(&mut self) -> IoResult<()> {
        match self {
            Self::Plain(socket) => socket.flush(),
            Self::Tls(stream) => stream.flush(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Method {
    Get,
    Post,
}

impl Method {
    fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
        }
    }
}

pub struct HttpRequest<'a> {
    pub method: Method,
    pub path: &'a str,
    pub content_type: &'a str,
    pub payload: &'a [u8],
    pub extra_headers: &'a [(&'a str, &'a str)],
    pub max_body: usize,
    pub timeout: Duration,
}

impl HttpRequest<'_> {
    fn encode_headers(&self, authority: &str) -> Result<String, HttpError> {
        if !self.path.starts_with('/')
            || self
                .path
                .bytes()
                .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
            || self.content_type.is_empty()
            || !valid_header_value(self.content_type)
            || self.payload.len() > self.max_body
        {
            return Err("Invalid native service request".into());
        }
        let mut headers = format!(
            "{} {} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\nContent-Type: {}\r\nContent-Length: {}\r\n",
            self.method.as_str(),
            self.path,
            self.content_type,
            self.payload.len()
        );
        for (name, value) in self.extra_headers {
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                || !valid_header_value(value)
                || [
                    "Host",
                    "Connection",
                    "Content-Type",
                    "Content-Length",
                    "Transfer-Encoding",
                ]
                .iter()
                .any(|reserved| name.eq_ignore_ascii_case(reserved))
            {
                return Err("Invalid native service header".into());
            }
            headers.push_str(name);
            headers.push_str(": ");
            headers.push_str(value);
            headers.push_str("\r\n");
        }
        headers.push_str("\r\n");
        if headers.len() > MAX_HEADERS {
            return Err("Native request headers exceed size limit".into());
        }
        Ok(headers)
    }
}

fn valid_header_value(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| !byte.is_ascii_control() || byte == b'\t')
}

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

pub fn request(
    transport: Transport,
    address: SocketAddr,
    request: HttpRequest<'_>,
) -> Result<HttpResponse, HttpError> {
    let authority = if matches!(&transport, Transport::ExternalHttp) {
        address.to_string()
    } else {
        format!("localhost:{}", address.port())
    };
    let headers = request.encode_headers(&authority)?;
    let deadline = Instant::now()
        .checked_add(request.timeout)
        .ok_or(HttpError::Timeout)?;
    let tls = match transport {
        Transport::ManagedTls => Some(ClientTls::local_until(deadline).map_err(HttpError::Io)?),
        Transport::ExternalHttp => None,
        #[cfg(test)]
        Transport::ConfiguredTls(tls) => Some(tls),
    };
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(HttpError::Timeout);
    }
    let socket = TcpStream::connect_timeout(&address, remaining.min(Duration::from_secs(5)))
        .map_err(HttpError::Io)?;
    let mut socket = match tls {
        Some(tls) => Connection::Tls(Box::new(
            tls.wrap_until(socket, deadline).map_err(HttpError::Io)?,
        )),
        None => Connection::Plain(DeadlineSocket::new(socket, deadline)),
    };
    socket
        .write_all(headers.as_bytes())
        .map_err(HttpError::Io)?;
    socket.write_all(request.payload).map_err(HttpError::Io)?;
    socket.flush().map_err(HttpError::Io)?;

    let response = read_response(socket, request.max_body)?;
    if Instant::now() >= deadline {
        return Err(HttpError::Timeout);
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::{HttpError, HttpRequest, Method, read_response};
    use std::io::{Error, ErrorKind};
    use std::time::Duration;

    #[test]
    fn timeout_detection_uses_io_identity() {
        for kind in [ErrorKind::TimedOut, ErrorKind::WouldBlock] {
            assert!(HttpError::Io(Error::new(kind, "opaque diagnostic")).is_timeout());
        }
        assert!(!HttpError::Io(Error::new(ErrorKind::ConnectionRefused, "timed out")).is_timeout());
        assert!(!HttpError::Invalid("timed out".into()).is_timeout());
    }

    #[test]
    fn rejects_request_header_overrides_and_control_characters() {
        for extra_headers in [
            &[("Content-Length", "0")][..],
            &[("Host", "untrusted")][..],
            &[("Authorization", "Bearer token\r\nInjected: value")][..],
        ] {
            let request = HttpRequest {
                method: Method::Post,
                path: "/health",
                content_type: "application/json",
                payload: &[],
                extra_headers,
                max_body: 32,
                timeout: Duration::from_secs(1),
            };
            assert!(request.encode_headers("localhost:1430").is_err());
        }
    }

    #[test]
    fn rejects_ambiguous_or_oversized_framing() {
        for bytes in [
            &b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Length: 2\r\n\r\nok"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: invalid\r\n\r\nok"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nTransfer-Encoding: chunked\r\n\r\nok"[..],
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\nok"[..],
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n100\r\n"[..],
        ] {
            assert!(read_response(bytes, 10).is_err());
        }
    }

    #[test]
    fn accepts_bounded_chunk_trailers_and_close_delimited_bodies() {
        for bytes in [
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\nX-Result: done\r\n\r\n"[..],
            &b"HTTP/1.0 200 OK\r\n\r\nok"[..],
        ] {
            assert_eq!(read_response(bytes, 10).unwrap().body, b"ok");
        }
    }

    #[test]
    fn handles_content_length_and_chunked_bodies() {
        assert_eq!(
            read_response(&b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok"[..], 10)
                .unwrap()
                .body,
            b"ok"
        );
        assert_eq!(
            read_response(
                &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n"[..],
                10
            )
            .unwrap()
            .body,
            b"ok"
        );
        assert!(read_response(&b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nok"[..], 10).is_err());
        assert!(read_response(&b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok"[..], 1).is_err());
    }
}
