#[cfg(windows)]
use super::ownership::RecoveredProcess;
use std::io::Result as IoResult;
use std::sync::MutexGuard;

use super::{ServiceError, health::health_ready, managed_child::ContainedChild, ownership};
use serde::Serialize;
use std::process::ExitStatus;
use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const SPEECH_STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum ServiceKey {
    Ai,
    Image,
    Speech,
}

struct ServiceDefinition {
    label: &'static str,
    binary: &'static str,
    override_variable: &'static str,
    port: u16,
}

impl ServiceKey {
    pub const ALL: [Self; 3] = [Self::Ai, Self::Image, Self::Speech];

    pub fn parse(value: &str) -> Result<Self, ServiceError> {
        match value {
            "ai" => Ok(Self::Ai),
            "image" => Ok(Self::Image),
            "speech" => Ok(Self::Speech),
            _ => Err(ServiceError::UnknownService(format!(
                "Unknown service '{value}'. Expected 'ai', 'image' or 'speech'."
            ))),
        }
    }

    const fn definition(self) -> ServiceDefinition {
        match self {
            Self::Ai => ServiceDefinition {
                label: "AI (local Llama.cpp)",
                binary: "zipeek-ai-server",
                override_variable: "ZIPEEK_TAURI_AI_SERVER_EXE",
                port: 1430,
            },
            Self::Image => ServiceDefinition {
                label: "Image generation server",
                binary: "zipeek-image-server",
                override_variable: "ZIPEEK_TAURI_IMAGE_SERVER_EXE",
                port: 1431,
            },
            Self::Speech => ServiceDefinition {
                label: "Speech (TTS, STT and Live STT)",
                binary: "zipeek-tts-stt",
                override_variable: "ZIPEEK_TAURI_SPEECH_SERVER_EXE",
                port: 8799,
            },
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Image => "image",
            Self::Speech => "speech",
        }
    }

    pub const fn label(self) -> &'static str {
        self.definition().label
    }

    pub const fn binary(self) -> &'static str {
        self.definition().binary
    }

    pub const fn override_variable(self) -> &'static str {
        self.definition().override_variable
    }

    pub fn address(self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.definition().port))
    }

    pub const fn startup_timeout(self) -> Duration {
        match self {
            Self::Ai | Self::Speech => SPEECH_STARTUP_TIMEOUT,
            Self::Image => STARTUP_TIMEOUT,
        }
    }
}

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
}

pub(super) struct ManagedProcess {
    pub(super) child: ManagedChild,
    pub(super) model_path: Option<std::path::PathBuf>,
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
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.try_wait()? {
                return Ok(status);
            }
            if std::time::Instant::now() >= deadline {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "Owned process did not terminate within five seconds",
                ));
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

#[derive(Default)]
pub(super) struct Registry {
    pub(super) processes: HashMap<ServiceKey, ManagedProcess>,
    pub(super) launching: HashSet<ServiceKey>,
    pub(super) stopping: HashSet<ServiceKey>,
    pub(super) failures: HashMap<ServiceKey, String>,
    pub(super) health: HashMap<ServiceKey, bool>,
}

#[derive(Default)]
pub(super) struct ServicesInner {
    pub(super) models: std::sync::Mutex<HashMap<String, std::path::PathBuf>>,
    pub(super) registry: Mutex<Registry>,
    pub(super) closing: AtomicBool,
}

#[derive(Clone)]
pub struct NativeServices(pub(super) Arc<ServicesInner>);

impl Default for NativeServices {
    fn default() -> Self {
        Self(Arc::new(ServicesInner {
            models: Mutex::new(HashMap::new()),
            registry: Mutex::new(Registry::default()),
            closing: AtomicBool::new(false),
        }))
    }
}

impl NativeServices {
    pub(super) fn lock(&self) -> Result<MutexGuard<'_, Registry>, ServiceError> {
        self.0
            .registry
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)
    }

    pub fn probe_health(&self) {
        for kind in ServiceKey::ALL {
            let ready = health_ready(kind);
            if let Ok(mut registry) = self.lock() {
                registry.health.insert(kind, ready);
                let exited = registry
                    .processes
                    .get_mut(&kind)
                    .and_then(|process| process.child.try_wait().ok().flatten());
                if let Some(exit) = exited {
                    registry.processes.remove(&kind);
                    ownership::forget(kind);
                    if !registry.stopping.contains(&kind) {
                        registry
                            .failures
                            .insert(kind, format!("Service exited unexpectedly: {exit}"));
                    }
                }
            }
        }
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
        {
            let mut registry = self.lock()?;
            if self.0.closing.load(Ordering::Acquire) {
                return Err(ServiceError::StateTransition("Zipeek is closing".into()));
            }
            if registry.launching.contains(&kind) || registry.stopping.contains(&kind) {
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
            registry.launching.insert(kind);
        }
        let result = self.launch(kind);
        {
            let mut registry = self.lock()?;
            registry.launching.remove(&kind);
            if let Err(message) = &result {
                registry.failures.insert(kind, message.to_string());
            }
        }
        result?;
        self.status_blocking(service)
    }

    pub fn stop_blocking(&self, service: &str) -> Result<ServiceStatus, ServiceError> {
        let kind = ServiceKey::parse(service)?;
        let _ = self.status_blocking(service)?;
        {
            let mut registry = self.lock()?;
            if registry.launching.contains(&kind) || registry.stopping.contains(&kind) {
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
            registry.stopping.insert(kind);
        }
        let result = self.terminate(kind);
        {
            let mut registry = self.lock()?;
            registry.stopping.remove(&kind);
            if let Err(message) = &result {
                registry.failures.insert(kind, message.to_string());
            } else {
                registry.failures.remove(&kind);
            }
        }
        result?;
        self.status_blocking(service)
    }

    pub fn status_blocking(&self, service: &str) -> Result<ServiceStatus, ServiceError> {
        let kind = ServiceKey::parse(service)?;
        let healthy = health_ready(kind);
        let candidate = Self::binary_path(kind)
            .ok()
            .and_then(|path| ownership::recover(kind, &path));
        let mut registry = self.lock()?;
        #[cfg(windows)]
        if let Some(process) = candidate {
            registry.processes.entry(kind).or_insert(ManagedProcess {
                child: ManagedChild::Recovered(process),
                model_path: None,
            });
        }
        #[cfg(not(windows))]
        let _ = candidate;
        registry.health.insert(kind, healthy);
        let mut exit = None;
        let pid = if let Some(process) = registry.processes.get_mut(&kind) {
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
        } else {
            None
        };
        if let Some(exit) = exit {
            registry.processes.remove(&kind);
            ownership::forget(kind);
            if !registry.stopping.contains(&kind) {
                registry
                    .failures
                    .insert(kind, format!("Service exited unexpectedly: {exit}"));
            }
        }
        let phase = if registry.stopping.contains(&kind) {
            ServicePhase::Stopping
        } else if registry.launching.contains(&kind) {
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
            ServicePhase::Starting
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
            ServicePhase::Failed => registry.failures.get(&kind).cloned().unwrap_or_default(),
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
    pub fn new() -> Self {
        let services = Self::default();
        let weak = Arc::downgrade(&services.0);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(5));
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
