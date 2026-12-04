mod generate;
#[cfg(windows)]
mod trust;
mod validation;

use std::{
    env,
    fs,
    path::{Path, PathBuf},
};

use clap::Subcommand;
use sha2::{Digest, Sha256};

use crate::error::Result;

#[derive(Clone, Copy, Debug, Subcommand)]
pub enum CertificateCommand {
    Prepare,
    Trust,
    RemoveTrust,
}

struct AuthorityDirectory(PathBuf);

struct CertificateDirectory {
    authority: AuthorityDirectory,
    server: PathBuf,
}

impl CertificateDirectory {
    fn new(root: &Path) -> Result<Self> {
        let user_data = if cfg!(windows) {
            env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            env::var_os("HOME")
                .map(|home| PathBuf::from(home).join("Library/Application Support"))
        } else {
            env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    env::var_os("HOME")
                        .map(|home| PathBuf::from(home).join(".local/share"))
                })
        }
        .filter(|path| path.is_absolute())
        .ok_or("Cannot resolve a private user data directory for the local development CA")?;
        Ok(Self {
            authority: AuthorityDirectory(user_data.join("zipeek/development-ca")),
            server: root.join("target/certificates"),
        })
    }

    fn ca(&self) -> PathBuf {
        self.authority.0.join("ca.pem")
    }

    fn ca_key(&self) -> PathBuf {
        self.authority.0.join("ca-key.pem")
    }

    fn server(&self) -> PathBuf {
        self.server.join("localhost.pem")
    }

    fn server_key(&self) -> PathBuf {
        self.server.join("localhost-key.pem")
    }
}

pub fn run(root: &Path, command: CertificateCommand) -> Result<()> {
    let directory = CertificateDirectory::new(root)?;
    match command {
        CertificateCommand::Prepare => {
            generate::prepare(&directory)?;
            println!("HTTPS certificate prepared in {}", directory.server.display());
            println!("Local CA: {}", directory.ca().display());
            println!("If not already trusted, run cargo make trust-certificates.");
        }
        CertificateCommand::Trust => {
            let der = validation::trusted_ca(&directory)?;
            println!("Trust local Zipeek CA SHA-256: {}", fingerprint(&der));
            change_trust(&der, TrustChange::Install)?;
        }
        CertificateCommand::RemoveTrust => {
            let pem = fs::read_to_string(directory.ca())?;
            let der = validation::certificate_der(&pem)?;
            validation::validate_ca_identity(&der)?;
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
