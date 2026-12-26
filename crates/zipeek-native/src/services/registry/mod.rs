use std::sync::MutexGuard;
use std::thread;

#[cfg(any(windows, target_os = "linux"))]
use super::ownership;
use super::{
    ServiceError,
    health::{self, HealthProbeError},
};
use std::{
    collections::HashMap,
    net::TcpStream,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use zipeek_local_tls::service::ServiceHealth;
#[cfg(any(windows, target_os = "linux"))]
use zipeek_local_tls::service::ServiceLease;

#[cfg(test)]
use super::health::observe_with_tls;
#[cfg(test)]
use zipeek_local_tls::ClientTls;

mod definition;
mod managed;
pub use definition::ServiceKey;
pub use managed::ManagedProcess;
#[cfg(test)]
pub use managed::{ManagedChild, ProcessExit};

pub use zipeek_local_tls::service::{
    ServiceFailure, ServiceFailureKind, ServicePhase, ServiceStatus,
};

#[derive(Default)]
pub(super) struct Registry {
    pub(super) processes: HashMap<ServiceKey, ManagedProcess>,
    transitions: HashMap<ServiceKey, Transition>,
    pub(super) failures: HashMap<ServiceKey, ServiceFailure>,
    epochs: HashMap<ServiceKey, u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Transition {
    ResolvingModels,
    Starting,
    Stopping,
}

impl Registry {
    pub(super) fn transition(&self, kind: ServiceKey) -> Option<Transition> {
        self.transitions.get(&kind).copied()
    }

    pub(super) fn begin_transition(&mut self, kind: ServiceKey, transition: Transition) -> u64 {
        self.transitions.insert(kind, transition);
        self.invalidate(kind)
    }

    pub(super) fn finish_transition(&mut self, kind: ServiceKey) {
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

    pub(super) fn transitioning(&self, kind: ServiceKey) -> bool {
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
    operations: [Mutex<()>; 3],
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
            operations: Default::default(),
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
    pub(super) fn observe_health(
        &self,
        kind: ServiceKey,
    ) -> Result<ServiceHealth, HealthProbeError> {
        #[cfg(test)]
        if let Some(tls) = self.0.test_tls.lock().ok().and_then(|tls| tls.clone()) {
            return observe_with_tls(kind, kind.address(), tls);
        }
        health::observe_health(kind)
    }

    pub(super) fn lock(&self) -> Result<MutexGuard<'_, Registry>, ServiceError> {
        self.0
            .registry
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)
    }

    pub fn operation_guard(&self, kind: ServiceKey) -> Result<MutexGuard<'_, ()>, ServiceError> {
        self.0.operations[kind.index()]
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)
    }

    pub fn probe_health(&self) {
        for kind in ServiceKey::ALL {
            if self.0.closing.load(Ordering::Acquire) {
                break;
            }
            if let Err(error) = self.observe_status(kind, true) {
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
        self.start_resolved(service, None)
    }

    pub(super) fn start_resolved(
        &self,
        service: &str,
        preparation: Option<u64>,
    ) -> Result<ServiceStatus, ServiceError> {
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
            let operation = self.operation_guard(kind)?;
            let mut registry = self.lock()?;
            if self.0.closing.load(Ordering::Acquire) {
                return Err(ServiceError::StateTransition("Zipeek is closing".into()));
            }
            if preparation.is_some_and(|epoch| {
                registry.epoch(kind) != epoch
                    || registry.transition(kind) != Some(Transition::ResolvingModels)
            }) {
                return Err(ServiceError::StateTransition(
                    "Service startup was superseded".into(),
                ));
            }
            if preparation.is_none() && registry.transitioning(kind) {
                return Err(ServiceError::StateTransition(format!(
                    "{} is already changing state",
                    kind.label()
                )));
            }
            if let Some(process) = registry.processes.get_mut(&kind) {
                if process
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                    .is_none()
                {
                    if preparation.is_some() {
                        registry.finish_transition(kind);
                    }
                    drop(registry);
                    drop(operation);
                    return self.status_blocking(service);
                }
                registry.processes.remove(&kind);
            }
            registry.failures.remove(&kind);
            registry.begin_transition(kind, Transition::Starting)
        };
        let result = self.launch(kind, epoch);
        {
            let mut registry = self.lock()?;
            if registry.epoch(kind) != epoch {
                return Err(ServiceError::StateTransition(
                    "Service startup was superseded".into(),
                ));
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
        if self.0.closing.load(Ordering::Acquire) {
            return Err(ServiceError::StateTransition("Zipeek is closing".into()));
        }
        let _ = self.status_blocking(service)?;
        let epoch = {
            let _operation = self.operation_guard(kind)?;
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
                return Err(ServiceError::StateTransition(
                    "Service stop was superseded".into(),
                ));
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

    #[cfg(any(windows, target_os = "linux"))]
    fn acquire_existing(
        &self,
        kind: ServiceKey,
        health: &ServiceHealth,
    ) -> Result<(ManagedProcess, ServiceHealth), ServiceError> {
        let executable = self.binary_path(kind)?;
        let mut process = ownership::recover(kind, &health.identity, &executable)
            .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
        let lease = ServiceLease::acquire(kind.kind())
            .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
        process
            .verify(kind, &executable)
            .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
        let verified = health::claim(kind, &health.identity, &lease)
            .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
        process
            .verify(kind, &executable)
            .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
        eprintln!(
            "Acquired verified {} service (PID {})",
            kind.name(),
            process.id()
        );
        Ok((
            ManagedProcess::recovered(process, executable, verified.identity.clone(), lease),
            verified,
        ))
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    fn acquire_existing(
        &self,
        _: ServiceKey,
        _: &ServiceHealth,
    ) -> Result<(ManagedProcess, ServiceHealth), ServiceError> {
        Err(ServiceError::NotOwned(
            "Automatic service acquisition is unsupported on this platform".into(),
        ))
    }

    fn observe_status(
        &self,
        kind: ServiceKey,
        recover: bool,
    ) -> Result<ServiceStatus, ServiceError> {
        let _operation = self.operation_guard(kind)?;
        let (epoch, should_probe, can_acquire) = {
            let registry = self.lock()?;
            (
                registry.epoch(kind),
                !registry.transitioning(kind) && !self.0.closing.load(Ordering::Acquire),
                recover && !registry.processes.contains_key(&kind),
            )
        };
        let (mut observed, probe_error) = match should_probe.then(|| self.observe_health(kind)) {
            Some(Ok(health)) => (Some(health), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        let occupied_unverified = should_probe
            && observed.is_none()
            && TcpStream::connect_timeout(&kind.address(), health::HEALTH_TIMEOUT).is_ok();
        let mut acquisition_error = if occupied_unverified {
            probe_error.as_ref().map(ToString::to_string)
        } else {
            None
        };
        let candidate = if should_probe && can_acquire {
            match observed
                .as_ref()
                .filter(|health| health.is_ready_for(kind.kind()))
            {
                Some(health) => match self.acquire_existing(kind, health) {
                    Ok((process, verified)) => {
                        observed = Some(verified);
                        Some(process)
                    }
                    Err(error) => {
                        acquisition_error = Some(error.to_string());
                        None
                    }
                },
                None => None,
            }
        } else {
            None
        };
        let mut registry = self.lock()?;
        let transitioning = registry.transitioning(kind);
        let current = should_probe
            && !transitioning
            && registry.epoch(kind) == epoch
            && !self.0.closing.load(Ordering::Acquire);
        if registry.epoch(kind) != epoch && !transitioning {
            return Err(ServiceError::StateTransition(
                "Service status changed during readiness observation".into(),
            ));
        }
        if current
            && !registry.processes.contains_key(&kind)
            && let Some(process) = candidate
        {
            registry.processes.insert(kind, process);
            registry.failures.remove(&kind);
        }
        let mut healthy = current
            && observed.as_ref().is_some_and(|health| {
                health.is_ready_for(kind.kind())
                    && registry
                        .processes
                        .get(&kind)
                        .is_none_or(|process| process.matches_health(health))
            });
        let mut exit = None;
        let pid = if let Some(process) = registry.processes.get_mut(&kind) {
            if transitioning {
                Some(process.id())
            } else {
                match process
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                {
                    None => Some(process.id()),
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
        }
        let phase = if registry.transition(kind) == Some(Transition::Stopping) {
            ServicePhase::Stopping
        } else if matches!(
            registry.transition(kind),
            Some(Transition::ResolvingModels | Transition::Starting)
        ) {
            ServicePhase::Starting
        } else if pid.is_some() && healthy {
            if registry
                .processes
                .get(&kind)
                .is_some_and(|p| p.is_spawned())
            {
                ServicePhase::Running
            } else {
                ServicePhase::Reconnected
            }
        } else if pid.is_some() {
            ServicePhase::Unreachable
        } else if healthy || (current && (occupied_unverified || observed.is_some())) {
            ServicePhase::External
        } else if registry.failures.contains_key(&kind) {
            ServicePhase::Failed
        } else {
            ServicePhase::Stopped
        };
        let message = match phase {
            ServicePhase::Running => "Running and healthy".into(),
            ServicePhase::Reconnected => "Automatically acquired a verified Zipeek service".into(),
            ServicePhase::Starting
                if registry.transition(kind) == Some(Transition::ResolvingModels) =>
            {
                "Waiting for model access and resolving configured models".into()
            }
            ServicePhase::Starting => "Starting; waiting for the health endpoint".into(),
            ServicePhase::Stopping => "Stopping service".into(),
            ServicePhase::External if !healthy => {
                "An unverified or non-ready listener occupies this endpoint".into()
            }
            ServicePhase::External => {
                "A service is responding, but this Zipeek instance does not own it".into()
            }
            ServicePhase::Stopped => "Stopped".into(),
            ServicePhase::Unreachable => match &probe_error {
                Some(error) => format!(
                    "Owned process is not responding at {}: {error}",
                    kind.endpoint()
                ),
                None => format!(
                    "Owned process does not match ready service identity at {}",
                    kind.endpoint()
                ),
            },
            ServicePhase::Failed => registry
                .failures
                .get(&kind)
                .map(ServiceFailure::summary)
                .unwrap_or_default()
                .to_owned(),
        };
        Ok(ServiceStatus {
            service: kind.kind(),
            label: kind.label().to_owned(),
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
            health: if current { observed } else { None },
            acquisition_error: if current { acquisition_error } else { None },
            executable: registry
                .processes
                .get(&kind)
                .and_then(|process| process.executable.as_ref())
                .map(|path| path.display().to_string()),
        })
    }
}

impl Drop for ServicesInner {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.registry.lock() {
            for (kind, mut process) in registry.processes.drain() {
                if let Err(error) = process.terminate(kind) {
                    eprintln!("Unable to stop owned {} service: {error}", kind.name());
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
                let Some(registry) = weak.upgrade() else {
                    break;
                };
                NativeServices(registry).probe_health();
                thread::sleep(Duration::from_secs(5));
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
    use super::*;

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
