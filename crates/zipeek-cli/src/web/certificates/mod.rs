#[cfg(windows)]
mod trust;

use std::path::Path;
use zipeek_local_tls::CertificateDirectory;

use clap::Subcommand;
use sha2::{Digest, Sha256};

use crate::error::Result;

#[derive(Clone, Copy, Debug, Subcommand)]
pub enum CertificateCommand {
    Prepare,
    Trust,
    RemoveTrust,
}

pub fn run(root: &Path, command: CertificateCommand) -> Result<()> {
    let directory = CertificateDirectory::development(root)?;
    match command {
        CertificateCommand::Prepare => {
            directory.prepare()?;
            println!(
                "HTTPS certificate prepared in {}",
                directory.server_directory().display()
            );
            println!("Local CA: {}", directory.ca().display());
            println!("If not already trusted, run cargo make trust-certificates.");
        }
        CertificateCommand::Trust => {
            let der = directory.trusted_ca()?;
            println!("Trust local Zipeek CA SHA-256: {}", fingerprint(&der));
            change_trust(&der, TrustChange::Install)?;
        }
        CertificateCommand::RemoveTrust => {
            let der = directory.ca_for_removal()?;
            println!("Remove local Zipeek CA SHA-256: {}", fingerprint(&der));
            change_trust(&der, TrustChange::Remove)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum TrustChange {
    Install,
    Remove,
}

#[cfg(windows)]
fn change_trust(der: &[u8], change: TrustChange) -> Result<()> {
    trust::change(der, change)
}

#[cfg(not(windows))]
fn change_trust(_der: &[u8], _change: TrustChange) -> Result<()> {
    Err("Automatic certificate trust management is available on Windows only; use your platform's certificate store to install or remove the CA certificate printed by the prepare command.".into())
}

fn fingerprint(der: &[u8]) -> String {
    Sha256::digest(der)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
