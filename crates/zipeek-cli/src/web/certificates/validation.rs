use std::{fs, net::Ipv6Addr};

use rcgen::KeyPair;
use time::{Duration, OffsetDateTime};
use x509_parser::{
    certificate::X509Certificate, extensions::GeneralName, parse_x509_certificate,
    pem::parse_x509_pem,
};

use super::{CertificateDirectory, generate::CA_NAME};
use crate::error::Result;

pub fn certificate_der(pem: &str) -> Result<Vec<u8>> {
    let (remaining, parsed) = parse_x509_pem(pem.as_bytes())
        .map_err(|error| format!("Invalid certificate PEM: {error}"))?;
    if parsed.label != "CERTIFICATE" || !remaining.iter().all(u8::is_ascii_whitespace) {
        return Err("Expected one certificate in PEM format".into());
    }
    Ok(parsed.contents)
}

fn parse(der: &[u8]) -> Result<X509Certificate<'_>> {
    let (remaining, certificate) = parse_x509_certificate(der)
        .map_err(|error| format!("Invalid X.509 certificate: {error}"))?;
    if !remaining.is_empty() {
        return Err("Unexpected trailing certificate data".into());
    }
    Ok(certificate)
}

pub fn validate_ca_identity(der: &[u8]) -> Result<X509Certificate<'_>> {
    let certificate = parse(der)?;
    let name_matches = certificate
        .subject()
        .iter_common_name()
        .any(|name| name.as_str().is_ok_and(|value| value == CA_NAME));
    if !name_matches
        || !certificate.is_ca()
        || certificate.subject() != certificate.issuer()
        || certificate.verify_signature(None).is_err()
    {
        return Err("Not a valid self-signed Zipeek local CA".into());
    }
    let constraints = certificate
        .name_constraints()?
        .ok_or("Local CA lacks name constraints")?;
    let permitted = constraints
        .value
        .permitted_subtrees
        .as_ref()
        .ok_or("Local CA lacks permitted subtrees")?;
    let ipv4 = [127, 0, 0, 1, 255, 255, 255, 255];
    let mut ipv6 = [255; 32];
    ipv6[..16].copy_from_slice(&Ipv6Addr::LOCALHOST.octets());
    let expected = [
        GeneralName::DNSName("localhost"),
        GeneralName::IPAddress(&ipv4),
        GeneralName::IPAddress(&ipv6),
    ];
    if !constraints.critical
        || permitted.len() != expected.len()
        || !expected
            .iter()
            .all(|name| permitted.iter().any(|subtree| &subtree.base == name))
    {
        return Err("Local CA has unexpected permitted names".into());
    }
    Ok(certificate)
}

pub fn validate_ca<'a>(der: &'a [u8], key: &KeyPair) -> Result<X509Certificate<'a>> {
    let certificate = validate_ca_identity(der)?;
    if certificate.public_key().subject_public_key.data.as_ref() != key.public_key_raw()
        || !certificate.validity().is_valid()
    {
        return Err(
            "Local CA expired or key does not match. Remove its trust before replacing it.".into(),
        );
    }
    Ok(certificate)
}

pub fn trusted_ca(directory: &CertificateDirectory) -> Result<Vec<u8>> {
    let der = certificate_der(&fs::read_to_string(directory.ca())?)?;
    let key = KeyPair::from_pem(&fs::read_to_string(directory.ca_key())?)?;
    validate_ca(&der, &key)?;
    Ok(der)
}

pub fn server_usable(directory: &CertificateDirectory, ca: &X509Certificate<'_>) -> Result<bool> {
    if !directory.server().try_exists()? || !directory.server_key().try_exists()? {
        return Ok(false);
    }
    let der = certificate_der(&fs::read_to_string(directory.server())?)?;
    let certificate = parse(&der)?;
    let key = KeyPair::from_pem(&fs::read_to_string(directory.server_key())?)?;
    if certificate.issuer() != ca.subject()
        || certificate.is_ca()
        || certificate.public_key().subject_public_key.data.as_ref() != key.public_key_raw()
        || certificate.verify_signature(Some(ca.public_key())).is_err()
        || !certificate.validity().is_valid()
        || certificate.validity().not_after > ca.validity().not_after
        || certificate.validity().not_after.timestamp()
            <= (OffsetDateTime::now_utc() + Duration::days(7)).unix_timestamp()
    {
        return Ok(false);
    }
    let Some(names) = certificate.subject_alternative_name()? else {
        return Ok(false);
    };
    let ipv6 = Ipv6Addr::LOCALHOST.octets();
    let expected = [
        GeneralName::DNSName("localhost"),
        GeneralName::IPAddress(&[127, 0, 0, 1]),
        GeneralName::IPAddress(&ipv6),
    ];
    let actual = &names.value.general_names;
    let server_auth = certificate
        .extended_key_usage()?
        .is_some_and(|usage| usage.value.server_auth);
    Ok(server_auth
        && actual.len() == expected.len()
        && expected.iter().all(|name| actual.contains(name)))
}
