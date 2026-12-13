use std::{io::Result as IoResult, net::SocketAddrV4};

use zipeek_local_tls::PairedClientTls;

use super::native_http::request_with;
pub use super::native_http::{HttpError, HttpRequest, HttpResponse, Method};

#[derive(Clone)]
pub struct RemoteHttpClient {
    tls: PairedClientTls,
}

impl RemoteHttpClient {
    pub fn from_trusted_ca(address: SocketAddrV4, ca_der: Vec<u8>) -> IoResult<Self> {
        Ok(Self {
            tls: PairedClientTls::from_trusted_ca(address, ca_der)?,
        })
    }

    pub fn request(&self, request: HttpRequest<'_>) -> Result<HttpResponse, HttpError> {
        let authority = self.tls.address().to_string();
        request_with(&authority, request, |deadline| {
            self.tls.connect_until(deadline).map_err(HttpError::Io)
        })
    }
}
