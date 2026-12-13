use std::{
    fs::{self, Metadata},
    io::ErrorKind,
    net::Ipv4Addr,
    path::Path,
    sync::Arc,
    time::Instant,
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DnType, ExtendedKeyUsagePurpose,
    GeneralSubtree, IsCa, Issuer, KeyPair, KeyUsagePurpose, NameConstraints,
};
use rustls::{ServerConfig, pki_types::PrivatePkcs8KeyDer};
use time::{Duration, OffsetDateTime};
use x509_parser::{extensions::GeneralName, parse_x509_certificate};

use super::super::{
    AuthorityDirectory, PREPARATION_LOCK_TIMEOUT, Result,
    generate::{create_private_directory, write_new},
    validation::certificate_der,
};
use crate::transport::server_config;

const CA_NAME: &str = "Zipeek LAN Gateway CA";

pub(super) struct LanAuthority {
    address: Ipv4Addr,
    pem: String,
    der: Vec<u8>,
    key: KeyPair,
    expiry: OffsetDateTime,
}

impl LanAuthority {
    pub(super) fn prepare(root: &Path, address: Ipv4Addr) -> Result<Self> {
        if !root.is_absolute() || !address.is_private() {
            return Err(
                "LAN authority requires an absolute private data path and private IPv4 address"
                    .into(),
            );
        }
        let directory = AuthorityDirectory(root.join("lan-gateway-ca"));
        create_private_directory(&directory.0)?;
        let metadata = fs::symlink_metadata(&directory.0)?;
        if !metadata.is_dir() || !private_permissions(&metadata) {
            return Err(
                "LAN authority directory must be a private, non-symlinked directory".into(),
            );
        }
        private_file_exists(&directory.0.join("prepare.lock"))?;
        let _lock = directory.lock_until(Instant::now() + PREPARATION_LOCK_TIMEOUT)?;
        let certificate_path = directory.0.join("ca.pem");
        let key_path = directory.0.join("ca-key.pem");
        match (
            private_file_exists(&certificate_path)?,
            private_file_exists(&key_path)?,
        ) {
            (false, false) => Self::create(&certificate_path, &key_path, address)?,
            (true, true) => {}
            _ => {
                return Err(
                    "Incomplete LAN authority; repair or rotate it explicitly before pairing"
                        .into(),
                );
            }
        }
        let pem = fs::read_to_string(certificate_path)?;
        let key = KeyPair::from_pem(&fs::read_to_string(key_path)?)?;
        let der = certificate_der(&pem)?;
        let expiry = Self::validate(&der, &key, address)?;
        Ok(Self {
            address,
            pem,
            der,
            key,
            expiry,
        })
    }

    fn create(certificate: &Path, private_key: &Path, address: Ipv4Addr) -> Result<()> {
        let now = OffsetDateTime::now_utc();
        let key = KeyPair::generate()?;
        let mut params = CertificateParams::new(Vec::new())?;
        params.distinguished_name.push(DnType::CommonName, CA_NAME);
        params.not_before = now - Duration::minutes(5);
        params.not_after = now + Duration::days(365);
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        params.name_constraints = Some(NameConstraints {
            permitted_subtrees: vec![GeneralSubtree::IpAddress(CidrSubnet::V4(
                address.octets(),
                [255; 4],
            ))],
            excluded_subtrees: Vec::new(),
        });
        let signed = params.self_signed(&key)?;
        write_new(private_key, &key.serialize_pem(), true)?;
        write_new(certificate, &signed.pem(), true)?;
        Ok(())
    }

    fn validate(der: &[u8], key: &KeyPair, address: Ipv4Addr) -> Result<OffsetDateTime> {
        let (remaining, certificate) = parse_x509_certificate(der)
            .map_err(|error| format!("Invalid LAN authority certificate: {error}"))?;
        let subject_matches = certificate
            .subject()
            .iter_common_name()
            .any(|name| name.as_str().is_ok_and(|value| value == CA_NAME));
        let constrained_ca = certificate.basic_constraints()?.is_some_and(|constraints| {
            constraints.value.ca && constraints.value.path_len_constraint == Some(0)
        });
        let signing_usage = certificate
            .key_usage()?
            .is_some_and(|usage| usage.value.key_cert_sign());
        if !remaining.is_empty()
            || !subject_matches
            || !constrained_ca
            || !signing_usage
            || certificate.subject() != certificate.issuer()
            || certificate.verify_signature(None).is_err()
            || certificate.public_key().subject_public_key.data.as_ref() != key.public_key_raw()
            || !certificate.validity().is_valid()
        {
            return Err(
                "Invalid, expired or mismatched LAN authority; explicit repair is required"
                    .into(),
            );
        }
        let constraints = certificate
            .name_constraints()?
            .ok_or("LAN authority lacks IP name constraints")?;
        let permitted = constraints
            .value
            .permitted_subtrees
            .as_ref()
            .ok_or("LAN authority lacks permitted IP addresses")?;
        let mut expected = [255; 8];
        expected[..4].copy_from_slice(&address.octets());
        if !constraints.critical
            || permitted.len() != 1
            || permitted[0].base != GeneralName::IPAddress(&expected)
            || constraints
                .value
                .excluded_subtrees
                .as_ref()
                .is_some_and(|subtrees| !subtrees.is_empty())
        {
            return Err(
                "LAN authority does not match the selected IP; explicit rotation and re-pairing are required"
                    .into(),
            );
        }
        let expiry =
            OffsetDateTime::from_unix_timestamp(certificate.validity().not_after.timestamp())?;
        if expiry <= OffsetDateTime::now_utc() + Duration::days(14) {
            return Err(
                "LAN authority expires within 14 days; explicit rotation and re-pairing are required"
                    .into(),
            );
        }
        Ok(expiry)
    }

    pub(super) fn issue(self) -> Result<(Vec<u8>, Arc<ServerConfig>)> {
        let now = OffsetDateTime::now_utc();
        let name = self.address.to_string();
        let issuer = Issuer::from_ca_cert_pem(&self.pem, self.key)?;
        let key = KeyPair::generate()?;
        let mut params = CertificateParams::new(vec![name.clone()])?;
        params.distinguished_name.push(DnType::CommonName, name);
        params.not_before = now - Duration::minutes(5);
        params.not_after = (now + Duration::days(90)).min(self.expiry);
        params.is_ca = IsCa::ExplicitNoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        params.use_authority_key_identifier_extension = true;
        let certificate = params.signed_by(&key, &issuer)?;
        let config = server_config(
            certificate.der().clone(),
            PrivatePkcs8KeyDer::from(key.serialize_der()),
        )?;
        Ok((self.der, config))
    }
}

fn private_file_exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && private_permissions(&metadata) => Ok(true),
        Ok(_) => Err("LAN authority files must be private regular files, not symlinks".into()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

#[cfg(unix)]
fn private_permissions(metadata: &Metadata) -> bool {
    metadata.permissions().mode() & 0o077 == 0
}

#[cfg(not(unix))]
fn private_permissions(_: &Metadata) -> bool {
    true
}
