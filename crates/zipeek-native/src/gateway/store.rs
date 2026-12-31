use super::{DeviceId, GatewayCredentials};
use crate::atomic_file::AtomicFile;
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(super) struct GrantStore(PathBuf);

impl GrantStore {
    pub fn new(root: &Path) -> Result<Self, String> {
        if !root.is_absolute() || root.is_symlink() {
            return Err("Gateway storage must be a private absolute directory".into());
        }
        let mut directory = fs::DirBuilder::new();
        directory.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.create(root).map_err(|error| error.to_string())?;
        Ok(Self(root.to_owned()))
    }

    pub fn transact<T>(
        &self,
        operation: impl FnOnce(&mut GatewayCredentials) -> Result<(T, bool), String>,
    ) -> Result<T, String> {
        for name in ["grants.lock", "grants.json", "grants.json.pending"] {
            let path = self.0.join(name);
            if path.is_symlink() || (path.exists() && !path.is_file()) {
                return Err("Invalid gateway storage resource".into());
            }
        }
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.0.join("grants.lock"))
            .map_err(|error| error.to_string())?;
        lock_until(&lock)?;
        if fs::metadata(self.0.join("grants.json")).is_ok_and(|value| value.len() > 16384) {
            return Err("Gateway grant storage exceeds its limit".into());
        }
        let file = AtomicFile::new(self.0.join("grants.json"))?;
        let mut registry = match file.read()? {
            Some(bytes) if bytes.len() <= 16384 => GatewayCredentials::decode(&bytes)?,
            Some(_) => return Err("Gateway grant storage exceeds its limit".into()),
            None => GatewayCredentials::default(),
        };
        let (value, changed) = operation(&mut registry)?;
        if changed {
            file.replace(&registry.encode()?)?;
        }
        Ok(value)
    }

    pub fn authenticate(&self, authorization: &str) -> Result<Option<DeviceId>, String> {
        self.transact(|registry| Ok((registry.authenticate(authorization), false)))
    }
}

fn lock_until(file: &File) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match file.try_lock_exclusive() {
            Ok(()) => return Ok(()),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                sleep(Duration::from_millis(10))
            }
            Err(_) => return Err("Gateway grant storage is busy".into()),
        }
    }
}
