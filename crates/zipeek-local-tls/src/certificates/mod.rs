mod generate;
mod lan;
mod validation;

pub use lan::LanServerTls;

use std::{
    env,
    error::Error,
    fs::{self, File, OpenOptions},
    io::{Error as IoError, ErrorKind},
    path::{Path, PathBuf},
    result,
    thread::sleep,
    time::{Duration, Instant},
};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

use fs2::{FileExt, lock_contended_error};

pub type Result<T> = result::Result<T, Box<dyn Error + Send + Sync>>;

const PREPARATION_LOCK_TIMEOUT: Duration = Duration::from_secs(30);

struct AuthorityDirectory(PathBuf);

impl AuthorityDirectory {
    fn lock_file(&self) -> Result<File> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&self.0)?;
        let mut options = OpenOptions::new();
        options.create(true).read(true).write(true).truncate(false);
        #[cfg(unix)]
        options.mode(0o600);
        Ok(options.open(self.0.join("prepare.lock"))?)
    }

    fn lock(&self) -> Result<File> {
        let lock = self.lock_file()?;
        FileExt::lock_exclusive(&lock)?;
        Ok(lock)
    }

    fn lock_until(&self, deadline: Instant) -> Result<File> {
        let lock = self.lock_file()?;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(IoError::new(
                    ErrorKind::TimedOut,
                    "Certificate preparation lock deadline exceeded",
                )
                .into());
            }
            match FileExt::try_lock_exclusive(&lock) {
                Ok(()) => return Ok(lock),
                Err(error)
                    if error.raw_os_error() == lock_contended_error().raw_os_error() =>
                {
                    sleep(remaining.min(Duration::from_millis(10)));
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
}

pub struct CertificateDirectory {
    authority: AuthorityDirectory,
    server: PathBuf,
}

impl CertificateDirectory {
    fn user_data() -> Result<PathBuf> {
        let root = if cfg!(windows) {
            env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
        } else {
            env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
                env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
        }
        .filter(|path| path.is_absolute())
        .ok_or("Cannot resolve a private user data directory for the local Zipeek CA")?;
        Ok(root.join("zipeek"))
    }

    pub fn development(root: &Path) -> Result<Self> {
        Ok(Self {
            authority: AuthorityDirectory(Self::user_data()?.join("development-ca")),
            server: root.join("target/certificates"),
        })
    }

    pub fn services() -> Result<Self> {
        Ok(Self::in_user_data(&Self::user_data()?))
    }

    pub fn in_user_data(root: &Path) -> Self {
        Self {
            authority: AuthorityDirectory(root.join("development-ca")),
            server: root.join("service-tls"),
        }
    }

    pub fn isolated(root: &Path) -> Self {
        Self {
            authority: AuthorityDirectory(root.join("ca")),
            server: root.join("server"),
        }
    }

    pub fn ca(&self) -> PathBuf {
        self.authority.0.join("ca.pem")
    }

    fn ca_key(&self) -> PathBuf {
        self.authority.0.join("ca-key.pem")
    }

    pub fn server_directory(&self) -> &Path {
        &self.server
    }

    pub fn server(&self) -> PathBuf {
        self.server.join("localhost.pem")
    }

    pub fn server_key(&self) -> PathBuf {
        self.server.join("localhost-key.pem")
    }

    pub(super) fn with_prepared<T>(&self, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        let _lock = self.authority.lock_until(Instant::now() + PREPARATION_LOCK_TIMEOUT)?;
        generate::prepare(self)?;
        operation()
    }

    pub fn prepare(&self) -> Result<()> {
        self.with_prepared(|| Ok(()))
    }

    pub fn trusted_ca(&self) -> Result<Vec<u8>> {
        let _lock = self.authority.lock()?;
        validation::trusted_ca(self)
    }

    pub fn ca_for_removal(&self) -> Result<Vec<u8>> {
        let _lock = self.authority.lock()?;
        let der = validation::certificate_der(&fs::read_to_string(self.ca())?)?;
        validation::validate_ca_identity(&der)?;
        Ok(der)
    }

    pub fn client_ca(&self) -> Result<Vec<u8>> {
        let _lock = self.authority.lock()?;
        self.read_client_ca()
    }

    pub(super) fn client_ca_until(&self, deadline: Instant) -> Result<Vec<u8>> {
        let _lock = self.authority.lock_until(deadline)?;
        self.read_client_ca()
    }

    fn read_client_ca(&self) -> Result<Vec<u8>> {
        let der = validation::certificate_der(&fs::read_to_string(self.ca())?)?;
        if !validation::validate_ca_identity(&der)?.validity().is_valid() {
            return Err("The Zipeek local CA is expired or not yet valid".into());
        }
        Ok(der)
    }

    pub(super) fn server_der(&self) -> Result<Vec<u8>> {
        validation::certificate_der(&fs::read_to_string(self.server())?)
    }
}
