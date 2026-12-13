use std::{
    io::{Error, ErrorKind, Result},
    net::SocketAddrV4,
    path::Path,
    sync::Arc,
};

use rustls::ServerConfig;
use tokio::net::TcpListener;

use super::authority::LanAuthority;
use crate::transport::TlsListener;

pub struct LanServerTls {
    address: SocketAddrV4,
    ca_der: Vec<u8>,
    config: Arc<ServerConfig>,
}

impl LanServerTls {
    pub fn prepare(root: &Path, address: SocketAddrV4) -> Result<Self> {
        if !address.ip().is_private() || address.port() == 0 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "LAN TLS requires a private IPv4 address and nonzero port",
            ));
        }
        let (ca_der, config) = LanAuthority::prepare(root, *address.ip())
            .and_then(LanAuthority::issue)
            .map_err(Error::other)?;
        Ok(Self {
            address,
            ca_der,
            config,
        })
    }

    pub const fn address(&self) -> SocketAddrV4 {
        self.address
    }

    pub fn ca_der(&self) -> &[u8] {
        &self.ca_der
    }

    pub fn listener(&self, listener: TcpListener) -> Result<TlsListener> {
        TlsListener::lan(listener, self.address, self.config.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        net::{Ipv4Addr, SocketAddrV4},
    };

    use rcgen::KeyPair;

    use tokio::net::TcpListener;

    use super::LanServerTls;
    use crate::{CertificateDirectory, PairedClientTls, fixture::TemporaryCertificateDirectory};

    const HOST: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 123);
    const OTHER: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 124);
    const ADDRESS: SocketAddrV4 = SocketAddrV4::new(HOST, 8443);

    #[test]
    fn authority_persists_across_leaf_issuance_and_is_separate_from_loopback() {
        let root = TemporaryCertificateDirectory::new().unwrap();
        let local = CertificateDirectory::in_user_data(root.path());
        local.prepare().unwrap();
        let local_ca = local.client_ca().unwrap();

        let first = LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        let paired = PairedClientTls::from_trusted_ca(ADDRESS, first.ca_der().to_vec()).unwrap();
        paired.handshake_with(first.config.clone()).unwrap();
        let next_address = SocketAddrV4::new(HOST, 8444);
        let second = LanServerTls::prepare(root.path(), next_address).unwrap();
        assert_eq!(second.address(), next_address);
        assert_eq!(first.ca_der(), second.ca_der());
        let next = PairedClientTls::from_trusted_ca(next_address, first.ca_der().to_vec()).unwrap();
        next.handshake_with(second.config.clone()).unwrap();
        assert_ne!(local_ca.as_slice(), first.ca_der());
        assert_eq!(local.client_ca().unwrap(), local_ca);
        let local_trust = PairedClientTls::from_trusted_ca(ADDRESS, local_ca).unwrap();
        assert!(local_trust.handshake_with(first.config.clone()).is_err());
    }

    #[test]
    fn rejects_wrong_identity_and_unrelated_authority() {
        let root = TemporaryCertificateDirectory::new().unwrap();
        let unrelated = TemporaryCertificateDirectory::new().unwrap();
        let server = LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        let other_server = LanServerTls::prepare(unrelated.path(), ADDRESS).unwrap();
        let wrong_ca = PairedClientTls::from_trusted_ca(ADDRESS, other_server.ca_der().to_vec())
            .unwrap();
        assert!(wrong_ca.handshake_with(server.config.clone()).is_err());
        let wrong_address = SocketAddrV4::new(OTHER, 8443);
        let wrong_host = PairedClientTls::from_trusted_ca(wrong_address, server.ca_der().to_vec())
            .unwrap();
        assert!(wrong_host.handshake_with(server.config.clone()).is_err());
        assert!(LanServerTls::prepare(root.path(), wrong_address).is_err());
        let reopened = LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        assert_eq!(server.ca_der(), reopened.ca_der());
    }

    #[test]
    fn invalid_endpoints_do_not_create_an_authority() {
        let root = TemporaryCertificateDirectory::new().unwrap();
        for address in [
            SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8443),
            SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8443),
            SocketAddrV4::new(Ipv4Addr::new(8, 8, 8, 8), 8443),
            SocketAddrV4::new(HOST, 0),
        ] {
            assert!(LanServerTls::prepare(root.path(), address).is_err());
        }
        assert!(!root.path().join("lan-gateway-ca").exists());
    }

    #[test]
    fn incomplete_and_mismatched_keys_are_never_replaced_automatically() {
        let root = TemporaryCertificateDirectory::new().unwrap();
        LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        let authority = root.path().join("lan-gateway-ca");
        let certificate = authority.join("ca.pem");
        let key = authority.join("ca-key.pem");
        let certificate_bytes = fs::read(&certificate).unwrap();
        fs::write(&key, KeyPair::generate().unwrap().serialize_pem()).unwrap();
        assert!(LanServerTls::prepare(root.path(), ADDRESS).is_err());
        assert_eq!(fs::read(&certificate).unwrap(), certificate_bytes);
        fs::remove_file(&certificate).unwrap();
        assert!(LanServerTls::prepare(root.path(), ADDRESS).is_err());
        assert!(!certificate.exists());
        assert!(key.exists());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_insecure_key_permissions_and_symlinks() {
        use std::{
            fs::Permissions,
            os::unix::fs::{PermissionsExt, symlink},
        };

        let root = TemporaryCertificateDirectory::new().unwrap();
        LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        let authority = root.path().join("lan-gateway-ca");
        let key = authority.join("ca-key.pem");
        let moved = authority.join("original-key.pem");
        fs::set_permissions(&key, Permissions::from_mode(0o644)).unwrap();
        assert!(LanServerTls::prepare(root.path(), ADDRESS).is_err());
        fs::set_permissions(&key, Permissions::from_mode(0o600)).unwrap();
        fs::rename(&key, &moved).unwrap();
        symlink(moved, key).unwrap();
        assert!(LanServerTls::prepare(root.path(), ADDRESS).is_err());
    }

    #[tokio::test]
    async fn refuses_loopback_and_wildcard_listener_bindings() {
        let root = TemporaryCertificateDirectory::new().unwrap();
        let server = LanServerTls::prepare(root.path(), ADDRESS).unwrap();
        for address in [Ipv4Addr::LOCALHOST, Ipv4Addr::UNSPECIFIED] {
            let listener = TcpListener::bind((address, 0)).await.unwrap();
            assert!(server.listener(listener).is_err());
        }
    }
}
