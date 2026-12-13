use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{ErrorKind, Write},
    net::Ipv6Addr,
    path::Path,
};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DnType, ExtendedKeyUsagePurpose,
    GeneralSubtree, IsCa, Issuer, KeyPair, KeyUsagePurpose, NameConstraints,
};
use time::{Duration, OffsetDateTime};

use super::{CertificateDirectory, validation};
use super::Result;

pub const CA_NAME: &str = "Zipeek Local Development CA";

pub(super) fn prepare(directory: &CertificateDirectory) -> Result<()> {
    create_private_directory(&directory.authority.0)?;
    create_private_directory(&directory.server)?;
    let ca_exists = directory.ca().try_exists()?;
    let key_exists = directory.ca_key().try_exists()?;
    match (ca_exists, key_exists) {
        (false, false) => create_ca(directory)?,
        (true, true) => {}
        _ => {
            return Err(
                "Incomplete local CA. Remove its trust before repairing or replacing the CA files."
                    .into(),
            );
        }
    }
    let ca_pem = fs::read_to_string(directory.ca())?;
    let ca_key = KeyPair::from_pem(&fs::read_to_string(directory.ca_key())?)?;
    let ca_der = validation::certificate_der(&ca_pem)?;
    let ca = validation::validate_ca(&ca_der, &ca_key)?;
    let now = OffsetDateTime::now_utc();
    let expiry = OffsetDateTime::from_unix_timestamp(ca.validity().not_after.timestamp())?;
    if expiry <= now + Duration::days(14) {
        return Err(format!(
            "Local CA expires within 14 days. Run cargo make remove-certificate-trust, then remove {} and prepare a new CA explicitly.",
            directory.authority.0.display(),
        ).into());
    }
    for path in [directory.server(), directory.server_key()] {
        let staging = path.with_extension("pem.staging");
        match fs::remove_file(staging) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    if validation::server_usable(directory, &ca)? {
        return Ok(());
    }
    let issuer = Issuer::from_ca_cert_pem(&ca_pem, ca_key)?;
    let key = KeyPair::generate()?;
    let mut params =
        CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into(), "::1".into()])?;
    params
        .distinguished_name
        .push(DnType::CommonName, "localhost");
    params.not_before = now - Duration::minutes(5);
    params.not_after = (now + Duration::days(90)).min(expiry);
    params.is_ca = IsCa::ExplicitNoCa;
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    params.use_authority_key_identifier_extension = true;
    let certificate = params.signed_by(&key, &issuer)?;
    replace_file(&directory.server_key(), &key.serialize_pem(), true)?;
    replace_file(&directory.server(), &certificate.pem(), false)?;
    Ok(())
}

fn create_ca(directory: &CertificateDirectory) -> Result<()> {
    let now = OffsetDateTime::now_utc();
    let key = KeyPair::generate()?;
    let mut params = CertificateParams::new(Vec::new())?;
    params.distinguished_name.push(DnType::CommonName, CA_NAME);
    params.not_before = now - Duration::minutes(5);
    params.not_after = now + Duration::days(365);
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::DnsName("localhost".into()),
            GeneralSubtree::IpAddress(CidrSubnet::V4([127, 0, 0, 1], [255; 4])),
            GeneralSubtree::IpAddress(CidrSubnet::V6(Ipv6Addr::LOCALHOST.octets(), [255; 16])),
        ],
        excluded_subtrees: Vec::new(),
    });
    let certificate = params.self_signed(&key)?;
    write_new(&directory.ca_key(), &key.serialize_pem(), true)?;
    write_new(&directory.ca(), &certificate.pem(), false)?;
    Ok(())
}

pub(super) fn create_private_directory(path: &Path) -> Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(path)?;
    Ok(())
}

pub(super) fn write_new(path: &Path, contents: &str, private: bool) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        options.mode(if private { 0o600 } else { 0o644 });
    }
    #[cfg(not(unix))]
    let _ = private;
    let mut file = options.open(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

fn replace_file(path: &Path, contents: &str, private: bool) -> Result<()> {
    let staging = path.with_extension("pem.staging");
    write_new(&staging, contents, private)?;
    if let Err(error) = fs::rename(&staging, path) {
        fs::remove_file(&staging)?;
        return Err(error.into());
    }
    Ok(())
}
