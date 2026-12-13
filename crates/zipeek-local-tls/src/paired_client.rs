use std::{
    io::{Error, ErrorKind, Result},
    net::{IpAddr, SocketAddr, SocketAddrV4},
    sync::Arc,
    time::Instant,
};

use rustls::{ClientConfig, pki_types::ServerName};
#[cfg(test)]
use rustls::ServerConfig;
use time::OffsetDateTime;
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use x509_parser::parse_x509_certificate;

#[cfg(test)]
use super::fixture::handshake;
use super::transport::{
    BlockingClientStream, client_config, connect_client, dial_client_until, wrap_client_until,
};

#[derive(Clone)]
pub struct PairedClientTls {
    address: SocketAddrV4,
    config: Arc<ClientConfig>,
    ca_validity: CaValidity,
}

#[derive(Clone, Copy)]
struct CaValidity {
    not_before: i64,
    not_after: i64,
}

impl CaValidity {
    fn from_der(der: &[u8]) -> Result<Self> {
        let (remaining, certificate) = parse_x509_certificate(der)
            .map_err(|error| Error::new(ErrorKind::InvalidData, format!("Invalid LAN CA: {error}")))?;
        if !remaining.is_empty()
            || !certificate.is_ca()
            || certificate.subject() != certificate.issuer()
            || certificate.verify_signature(None).is_err()
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Expected one self-signed LAN CA certificate",
            ));
        }
        let validity = Self {
            not_before: certificate.validity().not_before.timestamp(),
            not_after: certificate.validity().not_after.timestamp(),
        };
        validity.ensure_current()?;
        Ok(validity)
    }

    fn ensure_current(self) -> Result<()> {
        let now = OffsetDateTime::now_utc().unix_timestamp();
        if now < self.not_before || now >= self.not_after {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Trusted LAN CA is expired or not yet valid",
            ));
        }
        Ok(())
    }
}

impl PairedClientTls {
    pub fn from_trusted_ca(address: SocketAddrV4, ca_der: Vec<u8>) -> Result<Self> {
        if !address.ip().is_private() || address.port() == 0 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "LAN TLS requires a private IPv4 address and nonzero port",
            ));
        }
        let ca_validity = CaValidity::from_der(&ca_der)?;
        let config = client_config(ca_der)?;
        Ok(Self {
            address,
            config,
            ca_validity,
        })
    }

    pub const fn address(&self) -> SocketAddrV4 {
        self.address
    }

    fn server_name(&self) -> ServerName<'static> {
        ServerName::from(IpAddr::V4(*self.address.ip()))
    }

    pub fn connect_until(&self, deadline: Instant) -> Result<BlockingClientStream> {
        self.ca_validity.ensure_current()?;
        let socket = dial_client_until(SocketAddr::V4(self.address), deadline)?;
        wrap_client_until(&self.config, self.server_name(), socket, deadline)
    }

    #[cfg(test)]
    pub(super) fn handshake_with(&self, server: Arc<ServerConfig>) -> Result<()> {
        handshake(self.config.clone(), self.server_name(), server)
    }

    pub async fn connect(&self) -> Result<TlsStream<TcpStream>> {
        self.ca_validity.ensure_current()?;
        connect_client(
            &self.config,
            self.server_name(),
            SocketAddr::V4(self.address),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::{
        net::{Ipv4Addr, SocketAddrV4},
        sync::Arc,
    };

    use rcgen::{
        BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer,
        KeyPair, KeyUsagePurpose,
    };
    use rustls::{
        ServerConfig,
        crypto::aws_lc_rs::default_provider,
        pki_types::PrivatePkcs8KeyDer,
    };

    use super::PairedClientTls;

    const HOST: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 123);

    fn certificate_fixture(ip: Ipv4Addr) -> (Vec<u8>, Arc<ServerConfig>) {
        let ca_key = KeyPair::generate().unwrap();
        let mut ca_params = CertificateParams::new(Vec::new()).unwrap();
        ca_params
            .distinguished_name
            .push(DnType::CommonName, "Test LAN CA");
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign];
        let ca = ca_params.self_signed(&ca_key).unwrap();
        let issuer = Issuer::from_ca_cert_pem(&ca.pem(), ca_key).unwrap();

        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(vec![ip.to_string()]).unwrap();
        params.is_ca = IsCa::ExplicitNoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let certificate = params.signed_by(&key, &issuer).unwrap();
        let config = ServerConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.der().clone()],
                PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .unwrap();
        (ca.der().to_vec(), Arc::new(config))
    }

    #[test]
    fn requires_private_nonzero_endpoint_and_valid_ca() {
        let (ca, _) = certificate_fixture(HOST);
        for address in [
            SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8443),
            SocketAddrV4::new(Ipv4Addr::new(8, 8, 8, 8), 8443),
            SocketAddrV4::new(HOST, 0),
        ] {
            assert!(PairedClientTls::from_trusted_ca(address, ca.clone()).is_err());
        }
        let address = SocketAddrV4::new(HOST, 8443);
        assert!(PairedClientTls::from_trusted_ca(address, Vec::new()).is_err());
        assert_eq!(
            PairedClientTls::from_trusted_ca(address, ca).unwrap().address(),
            address
        );
    }

    #[test]
    fn verifies_the_paired_ca_and_exact_ip_identity() {
        let (ca, server) = certificate_fixture(HOST);
        let client =
            PairedClientTls::from_trusted_ca(SocketAddrV4::new(HOST, 8443), ca.clone()).unwrap();
        client.handshake_with(server.clone()).unwrap();
        let wrong_ip = Ipv4Addr::new(192, 168, 1, 124);
        let wrong_host =
            PairedClientTls::from_trusted_ca(SocketAddrV4::new(wrong_ip, 8443), ca).unwrap();
        assert!(wrong_host.handshake_with(server.clone()).is_err());
        let (wrong_ca, _) = certificate_fixture(HOST);
        let wrong_trust =
            PairedClientTls::from_trusted_ca(SocketAddrV4::new(HOST, 8443), wrong_ca).unwrap();
        assert!(wrong_trust.handshake_with(server).is_err());
    }
}
