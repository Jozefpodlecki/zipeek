use std::{io, path::Path};

use thiserror::Error;

use super::registry::ServiceKey;
use zipeek_local_tls::service::ServiceIdentity;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::RecoveredProcess;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::RecoveredProcess;

#[derive(Debug, Error)]
pub enum ProcessIdentityError {
    #[error("Process identity could not be established: {0}")]
    Io(#[from] io::Error),
    #[error("Process identity mismatch: {0}")]
    Mismatch(&'static str),
}

#[cfg(any(windows, target_os = "linux"))]
pub fn recover(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    executable: &Path,
) -> Result<RecoveredProcess, ProcessIdentityError> {
    let mut process = RecoveredProcess::open(identity.process_id)?;
    process.verify(kind, executable)?;
    Ok(process)
}

#[cfg(windows)]
pub fn verify_spawned(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    executable: &Path,
) -> Result<(), ProcessIdentityError> {
    recover(kind, identity, executable).map(|_| ())
}

#[cfg(target_os = "linux")]
pub use linux::verify_spawned;

#[cfg(not(any(windows, target_os = "linux")))]
pub fn verify_spawned(
    _: ServiceKey,
    _: &ServiceIdentity,
    _: &Path,
) -> Result<(), ProcessIdentityError> {
    Ok(())
}
