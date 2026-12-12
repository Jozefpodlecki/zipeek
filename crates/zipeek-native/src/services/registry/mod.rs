#[cfg(windows)]
use super::ownership::RecoveredProcess;
use std::io::Error as IoError;
use std::io::ErrorKind;
use std::io::Result as IoResult;
use std::sync::MutexGuard;
use std::thread;
use std::time::Instant;

use super::{
    ServiceError, health::health_ready, managed_child::ContainedChild, output::OutputTail,
    ownership,
};
use serde::Serialize;
use std::process::ExitStatus;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

#[cfg(test)]
use zipeek_local_tls::ClientTls;
#[cfg(test)]
use super::health::health_ready_with_tls;

mod definition;
pub use definition::ServiceKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServicePhase {
    Stopped,
    Starting,
    Running,
    Stopping,
    Failed,
    External,
    Reconnected,
    Unreachable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceFailureKind {
    Start,
    Stop,
    Exit,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceFailure {
    pub kind: ServiceFailureKind,
    pub details: String,
}

impl ServiceFailure {
    fn new(kind: ServiceFailureKind, details: String) -> Self {
        Self { kind, details }
    }

    fn summary(&self) -> &str {
        self.details.lines().next().unwrap_or_default()
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub service: &'static str,
    pub label: &'static str,
    pub phase: ServicePhase,
    pub running: bool,
    pub healthy: bool,
    pub owned: bool,
    pub pid: Option<u32>,
    pub model_path: Option<String>,
    pub message: String,
    pub failure: Option<ServiceFailure>,
}

pub(super) struct ManagedProcess {
    pub(super) child: ManagedChild,
    pub(super) model_path: Option<PathBuf>,
    pub(super) executable: Option<PathBuf>,
    pub(super) output: OutputTail,
}

impl ManagedProcess {
    fn diagnostic_context(&self, kind: ServiceKey, message: String) -> String {
        let executable = self.executable.as_ref().map_or_else(
            || kind.binary().to_owned(),
            |path| path.display().to_string(),
        );
        format!(
            "{message}\nExecutable: {executable}\nEndpoint: {}",
            kind.endpoint()
        )
    }

    fn exit_failure(&self, kind: ServiceKey, exit: ExitStatus) -> ServiceFailure {
        let message = self.diagnostic_context(kind, format!("Service exited unexpectedly: {exit}"));
        ServiceFailure::new(ServiceFailureKind::Exit, self.output.describe_exit(message))
    }
}

pub(super) enum ManagedChild {
    Spawned(ContainedChild),
    #[cfg(windows)]
    Recovered(RecoveredProcess),
}

impl ManagedChild {
    pub fn id(&self) -> u32 {
        match self {
            Self::Spawned(child) => child.id(),
            #[cfg(windows)]
            Self::Recovered(child) => child.id(),
        }
    }
    pub fn try_wait(&mut self) -> IoResult<Option<ExitStatus>> {
        match self {
            Self::Spawned(child) => child.try_wait(),
            #[cfg(windows)]
            Self::Recovered(child) => child.try_wait(),
        }
    }
    pub fn kill(&mut self) -> IoResult<()> {
        match self {
            Self::Spawned(child) => child.start_kill(),
            #[cfg(windows)]
            Self::Recovered(child) => child.kill(),
        }
    }
    pub fn wait(&mut self) -> IoResult<ExitStatus> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(IoError::new(
                    ErrorKind::TimedOut,
                    "Owned process did not terminate within five seconds",
                ));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

#[derive(Default)]
pub(super) struct Registry {
    pub(super) processes: HashMap<ServiceKey, ManagedProcess>,
    transitions: HashMap<ServiceKey, Transition>,
    pub(super) failures: HashMap<ServiceKey, ServiceFailure>,
    epochs: HashMap<ServiceKey, u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Transition {
    Starting,
    Stopping,
}

impl Registry {
    pub(super) fn transition(&self, kind: ServiceKey) -> Option<Transition> {
        self.transitions.get(&kind).copied()
    }

    fn begin_transition(&mut self, kind: ServiceKey, transition: Transition) -> u64 {
        self.transitions.insert(kind, transition);
        self.invalidate(kind)
    }

    fn finish_transition(&mut self, kind: ServiceKey) {
        self.transitions.remove(&kind);
        self.invalidate(kind);
    }

    pub(super) fn cancel_transitions(&mut self) {
        for kind in ServiceKey::ALL {
            self.invalidate(kind);
        }
        self.transitions.clear();
    }

    pub(super) fn epoch(&self, kind: ServiceKey) -> u64 {
        self.epochs.get(&kind).copied().unwrap_or_default()
    }

    fn invalidate(&mut self, kind: ServiceKey) -> u64 {
        let epoch = self.epochs.entry(kind).or_default();
        *epoch = epoch.wrapping_add(1);
        *epoch
    }

    fn transitioning(&self, kind: ServiceKey) -> bool {
        self.transition(kind).is_some()
    }
}

pub(super) struct ServicesInner {
    #[cfg(test)]
    pub(super) test_tls: Mutex<Option<ClientTls>>,
    pub(super) models: Mutex<HashMap<String, PathBuf>>,
    pub(super) service_root: Option<PathBuf>,
    pub(super) registry: Mutex<Registry>,
    pub(super) closing: AtomicBool,
    probes: [Mutex<()>; 3],
}

impl ServicesInner {
    fn new(service_root: Option<PathBuf>) -> Self {
        Self {
            #[cfg(test)]
            test_tls: Mutex::new(None),
            models: Mutex::new(HashMap::new()),
            service_root,
            registry: Mutex::new(Registry::default()),
            closing: AtomicBool::new(false),
            probes: Default::default(),
        }
    }
}

#[derive(Clone)]
pub struct NativeServices(pub(super) Arc<ServicesInner>);

impl Default for NativeServices {
    fn default() -> Self {
        Self(Arc::new(ServicesInner::new(None)))
    }
}

impl NativeServices {
    pub(super) fn health_ready(&self, kind: ServiceKey) -> bool {
        #[cfg(test)]
        if let Some(tls) = self.0.test_tls.lock().ok().and_then(|tls| tls.clone()) {
            return health_ready_with_tls(kind, kind.address(), tls);
        }
        health_ready(kind)
    }

    pub(super) fn lock(&self) -> Result<MutexGuard<'_, Registry>, ServiceError> {
        self.0
            .registry
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)
    }

    pub fn probe_health(&self) {
        for kind in ServiceKey::ALL {
            if self.0.closing.load(Ordering::Acquire) {
                break;
            }
            if let Err(error) = self.observe_status(kind, false) {
                eprintln!("Unable to observe {} service: {error}", kind.name());
            }
        }
    }

    pub fn record_start_preflight_failure(
        &self,
        service: &str,
        error: &ServiceError,
    ) -> Result<(), ServiceError> {
        let kind = ServiceKey::parse(service)?;
        let mut registry = self.lock()?;
        if !registry.transitioning(kind) {
            registry.failures.insert(
                kind,
                ServiceFailure::new(ServiceFailureKind::Start, error.to_string()),
            );
        }
        Ok(())
    }

    pub fn start_blocking(&self, service: &str) -> Result<ServiceStatus, ServiceError> {
        let kind = ServiceKey::parse(service)?;
        if self.0.closing.load(Ordering::Acquire) {
            return Err(ServiceError::StateTransition("Zipeek is closing".into()));
        }
        let existing = self.status_blocking(service)?;
        if existing.healthy
            && matches!(
                existing.phase,
                ServicePhase::External | ServicePhase::Reconnected | ServicePhase::Running
            )
        {
            return Ok(existing);
        }
        let epoch = {
            let mut registry = self.lock()?;
            if self.0.closing.load(Ordering::Acquire) {
                return Err(ServiceError::StateTransition("Zipeek is closing".into()));
            }
            if registry.transitioning(kind) {
                return Err(ServiceError::StateTransition(format!(
                    "{} is already changing state",
                    kind.label()
                )));
            }
            if let Some(process) = registry.processes.get_mut(&kind) {
                if process
                    .child
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                    .is_none()
                {
                    drop(registry);
                    return self.status_blocking(service);
                }
                registry.processes.remove(&kind);
                ownership::forget(kind);
            }
            registry.failures.remove(&kind);
            registry.begin_transition(kind, Transition::Starting)
        };
        let result = self.launch(kind, epoch);
        {
            let mut registry = self.lock()?;
            if registry.epoch(kind) != epoch {
                return Err(ServiceError::StateTransition("Service startup was superseded".into()));
            }
            registry.finish_transition(kind);
            if let Err(message) = &result {
                registry.failures.insert(
                    kind,
                    ServiceFailure::new(ServiceFailureKind::Start, message.to_string()),
                );
            }
        }
        result?;
        self.status_blocking(service)
    }

    pub fn stop_blocking(&self, service: &str) -> Result<ServiceStatus, ServiceError> {
        let kind = ServiceKey::parse(service)?;
        let _ = self.status_blocking(service)?;
        let epoch = {
            let mut registry = self.lock()?;
            if registry.transitioning(kind) {
                return Err(ServiceError::StateTransition(format!(
                    "{} is already changing state",
                    kind.label()
                )));
            }
            if !registry.processes.contains_key(&kind) {
                return Err(ServiceError::NotOwned(format!(
                    "{} is not owned by Zipeek; an external process cannot be stopped",
                    kind.label()
                )));
            }
            registry.begin_transition(kind, Transition::Stopping)
        };
        let result = self.terminate(kind, epoch);
        {
            let mut registry = self.lock()?;
            if registry.epoch(kind) != epoch {
                return Err(ServiceError::StateTransition("Service stop was superseded".into()));
            }
            registry.finish_transition(kind);
            if let Err(message) = &result {
                let details = registry.processes.get(&kind).map_or_else(
                    || message.to_string(),
                    |process| {
                        process
                            .output
                            .describe(process.diagnostic_context(kind, message.to_string()))
                    },
                );
                registry
                    .failures
                    .insert(kind, ServiceFailure::new(ServiceFailureKind::Stop, details));
            } else {
                registry.failures.remove(&kind);
            }
        }
        result?;
        self.status_blocking(service)
    }

    pub fn status_blocking(&self, service: &str) -> Result<ServiceStatus, ServiceError> {
        self.observe_status(ServiceKey::parse(service)?, true)
    }

    fn observe_status(&self, kind: ServiceKey, recover: bool) -> Result<ServiceStatus, ServiceError> {
        let _probe = self.0.probes[kind.index()].lock()
            .map_err(|_| ServiceError::RegistryUnavailable)?;
        let (epoch, should_probe) = {
            let registry = self.lock()?;
            (registry.epoch(kind), !registry.transitioning(kind) && !self.0.closing.load(Ordering::Acquire))
        };
        let observed = should_probe && self.health_ready(kind);
        let mut registry = self.lock()?;
        let transitioning = registry.transitioning(kind);
        let current = should_probe && !transitioning && registry.epoch(kind) == epoch
            && !self.0.closing.load(Ordering::Acquire);
        if registry.epoch(kind) != epoch && !transitioning {
            return Err(ServiceError::StateTransition("Service status changed during readiness observation".into()));
        }
        let mut healthy = current && observed;
        if current && recover && !registry.processes.contains_key(&kind) {
            let candidate = self.binary_path(kind).ok()
                .and_then(|path| ownership::recover(kind, &path).map(|process| (path, process)));
            #[cfg(not(windows))]
            let _ = candidate;
            #[cfg(windows)]
            if let Some((path, process)) = candidate {
                registry.processes.insert(kind, ManagedProcess {
                    child: ManagedChild::Recovered(process),
                    model_path: None,
                    executable: Some(path),
                    output: Default::default(),
                });
            }
        }
        let mut exit = None;
        let pid = if let Some(process) = registry.processes.get_mut(&kind) {
            if transitioning {
                Some(process.child.id())
            } else {
                match process
                    .child
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                {
                    None => Some(process.child.id()),
                    Some(code) => {
                        exit = Some(code);
                        None
                    }
                }
            }
        } else {
            None
        };
        if let Some(exit) = exit {
            healthy = false;
            registry.invalidate(kind);
            if let Some(process) = registry.processes.remove(&kind) {
                registry
                    .failures
                    .insert(kind, process.exit_failure(kind, exit));
            }
            ownership::forget(kind);
        }
        let phase = if registry.transition(kind) == Some(Transition::Stopping) {
            ServicePhase::Stopping
        } else if registry.transition(kind) == Some(Transition::Starting) {
            ServicePhase::Starting
        } else if pid.is_some() && healthy {
            if registry
                .processes
                .get(&kind)
                .is_some_and(|p| matches!(&p.child, ManagedChild::Spawned(_)))
            {
                ServicePhase::Running
            } else {
                ServicePhase::Reconnected
            }
        } else if pid.is_some() {
            ServicePhase::Unreachable
        } else if healthy {
            ServicePhase::External
        } else if registry.failures.contains_key(&kind) {
            ServicePhase::Failed
        } else {
            ServicePhase::Stopped
        };
        let message = match phase {
            ServicePhase::Running => "Running and healthy".into(),
            ServicePhase::Reconnected => "Reconnected to a previously managed process".into(),
            ServicePhase::Starting => "Starting; waiting for the health endpoint".into(),
            ServicePhase::Stopping => "Stopping service".into(),
            ServicePhase::External => {
                "An external service is healthy; Zipeek does not own it".into()
            }
            ServicePhase::Stopped => "Stopped".into(),
            ServicePhase::Unreachable => {
                format!("Owned process is not responding at {}", kind.endpoint())
            }
            ServicePhase::Failed => registry
                .failures
                .get(&kind)
                .map(ServiceFailure::summary)
                .unwrap_or_default()
                .to_owned(),
        };
        Ok(ServiceStatus {
            service: kind.name(),
            label: kind.label(),
            phase,
            running: pid.is_some(),
            healthy,
            owned: pid.is_some(),
            pid,
            model_path: registry
                .processes
                .get(&kind)
                .and_then(|p| p.model_path.as_ref())
                .map(|path| path.display().to_string()),
            message,
            failure: registry.failures.get(&kind).cloned(),
        })
    }
}

impl Drop for ServicesInner {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.registry.lock() {
            for (kind, mut process) in registry.processes.drain() {
                if process
                    .child
                    .kill()
                    .and_then(|_| process.child.wait())
                    .is_ok()
                    || matches!(process.child.try_wait(), Ok(Some(_)))
                {
                    ownership::forget(kind);
                }
            }
        }
    }
}

impl NativeServices {
    pub fn new(service_root: PathBuf) -> Self {
        let services = Self(Arc::new(ServicesInner::new(Some(service_root))));
        let weak = Arc::downgrade(&services.0);
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(5));
                let Some(registry) = weak.upgrade() else {
                    break;
                };
                NativeServices(registry).probe_health();
            }
        });
        services
    }

    pub async fn start(&self, service: String) -> Result<ServiceStatus, ServiceError> {
        let services = self.clone();
        tokio::task::spawn_blocking(move || services.start_blocking(&service))
            .await
            .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
    }

    pub async fn stop(&self, service: String) -> Result<ServiceStatus, ServiceError> {
        let services = self.clone();
        tokio::task::spawn_blocking(move || services.stop_blocking(&service))
            .await
            .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
    }

    pub async fn status(&self, service: String) -> Result<ServiceStatus, ServiceError> {
        let services = self.clone();
        tokio::task::spawn_blocking(move || services.status_blocking(&service))
            .await
            .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
    }
}

#[cfg(test)]
mod tests {
    use super::{Registry, ServiceKey, Transition};

    #[test]
    fn transition_epochs_fence_previous_operations() {
        let mut registry = Registry::default();
        let kind = ServiceKey::Image;
        let initial = registry.epoch(kind);
        let starting = registry.begin_transition(kind, Transition::Starting);
        assert_ne!(starting, initial);
        assert_eq!(registry.transition(kind), Some(Transition::Starting));
        registry.finish_transition(kind);
        assert_ne!(registry.epoch(kind), starting);
        let stopping = registry.begin_transition(kind, Transition::Stopping);
        assert_eq!(registry.transition(kind), Some(Transition::Stopping));
        registry.cancel_transitions();
        assert_ne!(registry.epoch(kind), stopping);
        assert_eq!(registry.transition(kind), None);
    }
}
