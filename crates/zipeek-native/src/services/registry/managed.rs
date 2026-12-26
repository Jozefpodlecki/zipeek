use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    io::{Error as IoError, ErrorKind, Result as IoResult},
    path::{Path, PathBuf},
    process::ExitStatus,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use thiserror::Error;
use zipeek_local_tls::service::*;

use super::ServiceKey;
#[cfg(any(windows, target_os = "linux"))]
use crate::services::ownership::RecoveredProcess;
use crate::services::{
    health::{self, ServiceControlError},
    managed_child::ContainedChild,
    output::OutputTail,
    ownership::{self, ProcessIdentityError},
};

const STOP_BUDGET: Duration = Duration::from_secs(8);
const FORCE_RESERVE: Duration = Duration::from_secs(2);
const WAIT_INTERVAL: Duration = Duration::from_millis(25);

#[derive(Debug, Error)]
pub enum ProcessTerminationError {
    #[error("Service process operation failed: {0}")]
    Process(#[from] IoError),
    #[error(transparent)]
    Identity(#[from] ProcessIdentityError),
    #[error(transparent)]
    Control(#[from] ServiceControlError),
    #[error("Acquired service has no verified ownership claim")]
    MissingClaim,
}

#[derive(Debug, Error)]
#[error("Service claim does not match the reserved process")]
pub struct ClaimMismatch;

enum ClaimState {
    Reserved(Arc<ServiceLease>),
    Confirmed {
        identity: ServiceIdentity,
        lease: Arc<ServiceLease>,
    },
    #[cfg(test)]
    Fixture,
}

pub struct ManagedProcess {
    child: ManagedChild,
    claim: ClaimState,
    pub model_path: Option<PathBuf>,
    pub executable: Option<PathBuf>,
    pub output: OutputTail,
}

impl ManagedProcess {
    pub fn spawned(
        child: ContainedChild,
        model_path: Option<PathBuf>,
        executable: PathBuf,
        output: OutputTail,
        lease: Arc<ServiceLease>,
    ) -> Self {
        Self {
            child: ManagedChild::Spawned(child),
            claim: ClaimState::Reserved(lease),
            model_path,
            executable: Some(executable),
            output,
        }
    }

    #[cfg(any(windows, target_os = "linux"))]
    pub fn recovered(
        child: RecoveredProcess,
        executable: PathBuf,
        identity: ServiceIdentity,
        lease: ServiceLease,
    ) -> Self {
        Self {
            child: ManagedChild::Recovered(child),
            claim: ClaimState::Confirmed {
                identity,
                lease: Arc::new(lease),
            },
            model_path: None,
            executable: Some(executable),
            output: OutputTail::default(),
        }
    }

    #[cfg(test)]
    pub fn test_child(child: ContainedChild) -> Self {
        Self {
            child: ManagedChild::Spawned(child),
            claim: ClaimState::Fixture,
            model_path: None,
            executable: None,
            output: OutputTail::default(),
        }
    }

    pub fn confirm(&mut self, identity: ServiceIdentity) -> Result<(), ClaimMismatch> {
        let ClaimState::Reserved(lease) = &self.claim else {
            return Err(ClaimMismatch);
        };
        if self.child.id() != identity.process_id {
            return Err(ClaimMismatch);
        }
        self.claim = ClaimState::Confirmed {
            identity,
            lease: lease.clone(),
        };
        Ok(())
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn is_spawned(&self) -> bool {
        matches!(&self.child, ManagedChild::Spawned(_))
    }

    pub fn try_wait(&mut self) -> IoResult<Option<ProcessExit>> {
        self.child.try_wait()
    }

    pub fn diagnostic_context(&self, kind: ServiceKey, message: String) -> String {
        let executable = self.executable.as_ref().map_or_else(
            || kind.binary().to_owned(),
            |path| path.display().to_string(),
        );
        format!(
            "{message}\nExecutable: {executable}\nEndpoint: {}",
            kind.endpoint()
        )
    }

    pub fn matches_health(&self, health: &ServiceHealth) -> bool {
        matches!(&self.claim, ClaimState::Confirmed { identity, lease }
            if *identity == health.identity
                && self.id() == health.identity.process_id
                && health.is_owned_by(lease.owner_id()))
    }

    pub fn terminate(&mut self, kind: ServiceKey) -> Result<(), ProcessTerminationError> {
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        let deadline = Instant::now() + STOP_BUDGET;
        let acquired = !self.is_spawned();
        match (&self.claim, &self.executable) {
            (ClaimState::Confirmed { identity, lease }, Some(executable)) => {
                match self.child.verify_listener(kind, identity, executable) {
                    Ok(()) => match health::request_shutdown(kind, identity, lease) {
                        Ok(()) => match self.child.wait_until(deadline - FORCE_RESERVE) {
                            Ok(_) => return Ok(()),
                            Err(error) if error.kind() == ErrorKind::TimedOut => {
                                eprintln!("Graceful shutdown timed out for {}", kind.name());
                            }
                            Err(error) => return Err(error.into()),
                        },
                        Err(error) => {
                            if self.child.try_wait()?.is_some() {
                                return Ok(());
                            }
                            if acquired && !error.permits_forced_shutdown() {
                                return Err(error.into());
                            }
                            eprintln!("Graceful shutdown unavailable for {}: {error}", kind.name());
                        }
                    },
                    Err(error) => {
                        if self.child.try_wait()?.is_some() {
                            return Ok(());
                        }
                        if acquired {
                            return Err(error.into());
                        }
                        eprintln!(
                            "Graceful shutdown identity check failed for {}: {error}",
                            kind.name()
                        );
                    }
                }
            }
            _ if acquired => return Err(ProcessTerminationError::MissingClaim),
            _ => {}
        }
        if self.child.try_wait()?.is_none() {
            #[cfg(any(windows, target_os = "linux"))]
            if let ManagedChild::Recovered(process) = &mut self.child {
                let path = self
                    .executable
                    .as_ref()
                    .ok_or(ProcessTerminationError::MissingClaim)?;
                process.verify_identity(path)?;
            }
            if let Err(error) = self.child.kill() {
                if self.child.try_wait()?.is_none() {
                    return Err(error.into());
                }
            }
        }
        self.child.wait_until(deadline)?;
        Ok(())
    }

    pub fn exit_failure(&self, kind: ServiceKey, exit: ProcessExit) -> ServiceFailure {
        let message = self.diagnostic_context(kind, format!("Service exited unexpectedly: {exit}"));
        ServiceFailure::new(ServiceFailureKind::Exit, self.output.describe_exit(message))
    }
}

#[derive(Debug)]
pub enum ProcessExit {
    Known(ExitStatus),
    #[cfg(target_os = "linux")]
    Unavailable,
}

impl Display for ProcessExit {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Known(status) => Display::fmt(status, formatter),
            #[cfg(target_os = "linux")]
            Self::Unavailable => formatter.write_str("exit code unavailable for acquired process"),
        }
    }
}

pub enum ManagedChild {
    Spawned(ContainedChild),
    #[cfg(any(windows, target_os = "linux"))]
    Recovered(RecoveredProcess),
}

impl ManagedChild {
    fn id(&self) -> u32 {
        match self {
            Self::Spawned(child) => child.id(),
            #[cfg(any(windows, target_os = "linux"))]
            Self::Recovered(child) => child.id(),
        }
    }

    fn try_wait(&mut self) -> IoResult<Option<ProcessExit>> {
        match self {
            Self::Spawned(child) => child.try_wait().map(|exit| exit.map(ProcessExit::Known)),
            #[cfg(windows)]
            Self::Recovered(child) => child.try_wait().map(|exit| exit.map(ProcessExit::Known)),
            #[cfg(target_os = "linux")]
            Self::Recovered(child) => child
                .has_exited()
                .map(|exited| exited.then_some(ProcessExit::Unavailable)),
        }
    }

    fn verify_listener(
        &mut self,
        kind: ServiceKey,
        identity: &ServiceIdentity,
        executable: &Path,
    ) -> Result<(), ProcessIdentityError> {
        if self.id() != identity.process_id {
            return Err(ProcessIdentityError::Mismatch("reported PID"));
        }
        match self {
            Self::Spawned(_) => ownership::verify_spawned(kind, identity, executable),
            #[cfg(any(windows, target_os = "linux"))]
            Self::Recovered(process) => process.verify(kind, executable),
        }
    }

    fn kill(&mut self) -> IoResult<()> {
        match self {
            Self::Spawned(child) => child.start_kill(),
            #[cfg(any(windows, target_os = "linux"))]
            Self::Recovered(child) => child.kill(),
        }
    }

    pub fn wait_until(&mut self, deadline: Instant) -> IoResult<ProcessExit> {
        loop {
            if let Some(status) = self.try_wait()? {
                return Ok(status);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(IoError::new(
                    ErrorKind::TimedOut,
                    "Owned process did not terminate before the deadline",
                ));
            }
            thread::sleep(remaining.min(WAIT_INTERVAL));
        }
    }
}
