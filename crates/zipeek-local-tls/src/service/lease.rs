use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

use fs2::{FileExt, lock_contended_error};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::CertificateDirectory;
use super::{ServiceIdentity, ServiceInstanceId, ServiceKind, ServiceOwnerId, valid_instance_id};

#[derive(Debug, Error)]
pub enum ServiceLeaseError {
    #[error("Service ownership is already reserved by another host")]
    Busy,
    #[error("Service ownership transaction is busy")]
    TransactionBusy,
    #[error("Service ownership does not match the requested service identity")]
    IdentityMismatch,
    #[error("Service ownership storage: {0}")]
    Io(#[from] io::Error),
    #[error("Service ownership record: {0}")]
    Record(#[from] serde_json::Error),
}

#[derive(Serialize, Deserialize)]
pub struct LeaseCredential {
    pub owner_id: ServiceOwnerId,
    secret: String,
}

impl LeaseCredential {
    fn new() -> Self {
        Self {
            owner_id: ServiceOwnerId(Uuid::new_v4().to_string()),
            secret: format!("{}{}", Uuid::new_v4(), Uuid::new_v4()),
        }
    }

    pub fn matches(&self, other: &Self) -> bool {
        self.owner_id == other.owner_id && self.secret.len() == other.secret.len()
            && self.secret.bytes().zip(other.secret.bytes())
                .fold(0u8, |difference, (a, b)| difference | (a ^ b)) == 0
    }
}

#[derive(Serialize, Deserialize)]
pub struct ControlRequest {
    pub instance_id: ServiceInstanceId,
    pub credential: LeaseCredential,
}

pub struct ServiceLease {
    lock: Option<File>,
    root: PathBuf,
    kind: ServiceKind,
    credential: LeaseCredential,
}

impl ServiceLease {
    pub fn acquire(kind: ServiceKind) -> Result<Self, ServiceLeaseError> {
        Self::acquire_in(&ownership_directory()?, kind)
    }

    pub fn owner_id(&self) -> &ServiceOwnerId {
        &self.credential.owner_id
    }

    pub fn control_payload(&self, identity: &ServiceIdentity) -> Result<Vec<u8>, ServiceLeaseError> {
        if !identity.is_compatible(self.kind) {
            return Err(ServiceLeaseError::IdentityMismatch);
        }
        let request = ControlRequest {
            instance_id: identity.instance_id.clone(),
            credential: LeaseCredential {
                owner_id: self.credential.owner_id.clone(),
                secret: self.credential.secret.clone(),
            },
        };
        Ok(serde_json::to_vec(&request)?)
    }

    pub(super) fn acquire_in(root: &Path, kind: ServiceKind) -> Result<Self, ServiceLeaseError> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(root)?;
        let _transaction = LeaseTransaction::begin(root, kind)?;
        let lock = open_private(&lock_path(root, kind), true)?;
        match FileExt::try_lock_exclusive(&lock) {
            Ok(()) => {}
            Err(error) if lock_busy(&error) => return Err(ServiceLeaseError::Busy),
            Err(error) => return Err(error.into()),
        }
        let credential = LeaseCredential::new();
        let bytes = serde_json::to_vec(&credential)?;
        let mut record = open_private(&record_path(root, kind), true)?;
        record.set_len(0)?;
        record.write_all(&bytes)?;
        record.sync_all()?;
        Ok(Self {
            lock: Some(lock),
            root: root.to_path_buf(),
            kind,
            credential,
        })
    }
}

impl Drop for ServiceLease {
    fn drop(&mut self) {
        match LeaseTransaction::begin(&self.root, self.kind) {
            Ok(_transaction) => {
                if let Err(error) = fs::remove_file(record_path(&self.root, self.kind)) {
                    if error.kind() != io::ErrorKind::NotFound {
                        eprintln!("Unable to remove service ownership record: {error}");
                    }
                }
                drop(self.lock.take());
            }
            Err(error) => {
                eprintln!("Unable to clean up service ownership record: {error}");
                drop(self.lock.take());
            }
        }
    }
}

const TRANSACTION_TIMEOUT: Duration = Duration::from_millis(150);
const TRANSACTION_RETRY: Duration = Duration::from_millis(5);

pub struct LeaseTransaction {
    lock: File,
    root: PathBuf,
    kind: ServiceKind,
}

impl LeaseTransaction {
    pub fn begin(root: &Path, kind: ServiceKind) -> Result<Self, ServiceLeaseError> {
        verify_private(root, true)?;
        let file = open_private(&root.join(format!("{}.transaction.lock", kind.name())), true)?;
        let deadline = Instant::now() + TRANSACTION_TIMEOUT;
        loop {
            match FileExt::try_lock_exclusive(&file) {
                Ok(()) => return Ok(Self {
                    lock: file,
                    root: root.to_path_buf(),
                    kind,
                }),
                Err(error) if lock_busy(&error) => {
                    if Instant::now() >= deadline {
                        return Err(ServiceLeaseError::TransactionBusy);
                    }
                    thread::sleep(TRANSACTION_RETRY);
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    pub fn active_credential(
        &self,
    ) -> Result<Option<LeaseCredential>, ServiceLeaseError> {
        let lock = match open_private(&lock_path(&self.root, self.kind), false) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        match FileExt::try_lock_exclusive(&lock) {
            Ok(()) => Ok(None),
            Err(error) if lock_busy(&error) => Ok(Some(read_credential(&record_path(&self.root, self.kind))?)),
            Err(error) => Err(error.into()),
        }
    }
}

impl Drop for LeaseTransaction {
    fn drop(&mut self) {
        if let Err(error) = FileExt::unlock(&self.lock) {
            eprintln!("Unable to release service ownership transaction: {error}");
        }
    }
}

pub fn ownership_directory() -> io::Result<PathBuf> {
    let certificates = CertificateDirectory::services().map_err(io::Error::other)?;
    Ok(certificates.server_directory().join("ownership"))
}

fn lock_path(root: &Path, kind: ServiceKind) -> PathBuf {
    root.join(format!("{}.lock", kind.name()))
}

fn record_path(root: &Path, kind: ServiceKind) -> PathBuf {
    root.join(format!("{}.json", kind.name()))
}

fn verify_private(path: &Path, directory: bool) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || (directory && !metadata.is_dir())
        || (!directory && !metadata.is_file()) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid service ownership path"));
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Service ownership path is not private"));
    }
    Ok(())
}

fn open_private(path: &Path, create: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(create).truncate(false);
    #[cfg(unix)]
    options.mode(0o600);
    match verify_private(path, false) {
        Ok(()) => {},
        Err(error) if create && error.kind() == io::ErrorKind::NotFound => {},
        Err(error) => return Err(error),
    }
    let file = options.open(path)?;
    verify_private(path, false)?;
    Ok(file)
}

fn read_credential(path: &Path) -> Result<LeaseCredential, ServiceLeaseError> {
    let file = open_private(path, false)?;
    let mut bytes = Vec::new();
    file.take(2049).read_to_end(&mut bytes)?;
    if bytes.len() > 2048 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Oversized ownership record").into());
    }
    let credential: LeaseCredential = serde_json::from_slice(&bytes)?;
    if !valid_instance_id(&credential.owner_id.0)
        || credential.secret.len() != 72
        || !credential.secret.as_bytes().chunks_exact(36).all(|part| {
            std::str::from_utf8(part).is_ok_and(valid_instance_id)
        })
    {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid ownership credential").into());
    }
    Ok(credential)
}

fn lock_busy(error: &io::Error) -> bool {
    error.raw_os_error() == lock_contended_error().raw_os_error()
}


#[cfg(test)]
mod tests {
    use super::{LeaseTransaction, ServiceKind, ServiceLease, ServiceLeaseError, open_private, record_path};
    use std::{env, fs, io::Write, path::PathBuf};
    use uuid::Uuid;

    struct TestRoot(PathBuf);

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn transaction_blocks_same_kind_not_other_services() {
        let root = TestRoot(env::temp_dir().join(format!("zipeek-transaction-{}", Uuid::new_v4())));
        let lease = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        let gate = LeaseTransaction::begin(&root.0, ServiceKind::Ai).unwrap();
        assert!(matches!(ServiceLease::acquire_in(&root.0, ServiceKind::Ai), Err(ServiceLeaseError::TransactionBusy)));
        let speech = ServiceLease::acquire_in(&root.0, ServiceKind::Speech).unwrap();
        drop(speech);
        drop(gate);
        drop(lease);
    }

    #[test]
    fn stale_record_without_lease_cannot_authorize_control() {
        let root = TestRoot(env::temp_dir().join(format!("zipeek-stale-{}", Uuid::new_v4())));
        let lease = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        let old_owner = lease.owner_id().clone();
        let bytes = serde_json::to_vec(&lease.credential).unwrap();
        drop(lease);
        let mut record = open_private(&record_path(&root.0, ServiceKind::Ai), true).unwrap();
        record.write_all(&bytes).unwrap();
        drop(record);
        let gate = LeaseTransaction::begin(&root.0, ServiceKind::Ai).unwrap();
        assert!(gate.active_credential().unwrap().is_none());
        drop(gate);
        let next = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        assert_ne!(&old_owner, next.owner_id());
    }
}
