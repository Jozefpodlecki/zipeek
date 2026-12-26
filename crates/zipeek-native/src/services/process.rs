use super::{
    NativeServices, ServiceError,
    health::{self, HEALTH_TIMEOUT},
    managed_child::ContainedChild,
    output::OutputTail,
    ownership,
    registry::*,
};
use crate::downloads::catalog::ModelSlot;
use std::collections::HashMap;
use std::mem::take;
use std::{
    env,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, atomic::Ordering},
    thread,
    time::{Duration, Instant},
};
use thiserror::Error;
use zipeek_local_tls::{CertificateDirectory, service::*};

const STARTUP_INTERVAL: Duration = Duration::from_millis(200);

#[derive(Debug, Error)]
enum SpawnClaimError {
    #[error(transparent)]
    Identity(#[from] ownership::ProcessIdentityError),
    #[error(transparent)]
    Control(#[from] health::ServiceControlError),
}

impl SpawnClaimError {
    fn retryable(&self) -> bool {
        matches!(self, Self::Control(error) if error.retryable_claim())
    }
}

fn claim_spawned(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    path: &Path,
    lease: &ServiceLease,
) -> Result<ServiceHealth, SpawnClaimError> {
    ownership::verify_spawned(kind, identity, path)?;
    let verified = health::claim(kind, identity, lease)?;
    ownership::verify_spawned(kind, &verified.identity, path)?;
    Ok(verified)
}

fn binary_candidates(
    host_directory: Option<&Path>,
    installed: Option<PathBuf>,
    filename: &str,
    development: bool,
) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(3);
    if let Some(directory) = host_directory {
        candidates.push(directory.join(filename));
        if development
            && directory.file_name().is_some_and(|name| name == "debug")
            && let Some(target) = directory.parent()
        {
            candidates.push(target.join("release").join(filename));
        }
    }
    if let Some(path) = installed {
        if development {
            candidates.push(path);
        } else {
            candidates.insert(0, path);
        }
    }
    candidates
}

impl NativeServices {
    pub fn binary_path(&self, kind: ServiceKey) -> Result<PathBuf, ServiceError> {
        if let Some(path) = env::var_os(kind.override_variable()) {
            let path = PathBuf::from(path);
            if !path.is_absolute() {
                return Err(ServiceError::InvalidExecutablePath(format!(
                    "{} must be an absolute path",
                    kind.override_variable()
                )));
            }
            if !path.is_file() {
                return Err(ServiceError::ExecutableMissing(format!(
                    "{} points to a missing executable or non-file: {}",
                    kind.override_variable(),
                    path.display()
                )));
            }
            return Ok(path);
        }

        let filename = format!("{}{}", kind.binary(), env::consts::EXE_SUFFIX);
        let mut searched = Vec::new();
        let executable = match env::current_exe() {
            Ok(executable) => Some(executable),
            Err(error) => {
                searched.push(format!("Cannot locate application executable: {error}"));
                None
            }
        };
        let host_directory = executable.as_deref().and_then(Path::parent);
        if executable.is_some() && host_directory.is_none() {
            searched.push("Application executable has no parent directory".to_owned());
        }
        let installed = self
            .0
            .service_root
            .as_ref()
            .map(|root| root.join(kind.name()).join(&filename));
        let candidates =
            binary_candidates(host_directory, installed, &filename, cfg!(debug_assertions));
        for path in candidates {
            if path.is_file() {
                return Ok(path);
            }
            searched.push(path.display().to_string());
        }
        if self.0.service_root.is_none() {
            searched.push("Service installation directory is not configured".to_owned());
        }
        Err(ServiceError::ExecutableMissing(format!(
            "Executable missing: {filename}. Searched: {}. Place it beside Zipeek, build release services for development, install the service, or set {} to an absolute executable path.",
            searched.join("; "),
            kind.override_variable()
        )))
    }

    pub(super) fn launch(&self, kind: ServiceKey, epoch: u64) -> Result<(), ServiceError> {
        if self.0.closing.load(Ordering::Acquire) {
            return Err(ServiceError::StateTransition("Zipeek is closing".into()));
        }
        if TcpStream::connect_timeout(&kind.address(), HEALTH_TIMEOUT).is_ok() {
            return Err(ServiceError::PortOccupied(format!(
                "Port {} is already occupied by an external process. Zipeek will not claim it.",
                kind.address()
            )));
        }
        let lease = Arc::new(
            ServiceLease::acquire(kind.kind())
                .map_err(|error| ServiceError::NotOwned(error.to_string()))?,
        );
        let path = self.binary_path(kind)?;
        if !path.is_file() {
            return Err(ServiceError::ExecutableMissing(format!(
                "Executable missing: {}. Build release services for development, install the service for production, or set {}.",
                path.display(),
                kind.override_variable()
            )));
        }
        let certificates = CertificateDirectory::services().map_err(|error| {
            ServiceError::ProcessFailure(format!("Cannot locate service TLS certificates: {error}"))
        })?;
        certificates.prepare().map_err(|error| {
            ServiceError::ProcessFailure(format!(
                "Cannot prepare service TLS certificates: {error}"
            ))
        })?;
        let mut command = Command::new(&path);
        let models = self
            .0
            .models
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)?;
        command.envs(models.iter());
        let model_path = if kind.name() == "ai" {
            models.get("ZIPEEK_AI_MODEL_PATH").cloned()
        } else {
            None
        };
        if kind.name() == "image" && models.contains_key("ZIPEEK_IMAGE_MODEL_DIR") {
            command.env("ZIPEEK_IMAGE_BACKEND", "sdxl");
        }
        drop(models);
        match kind {
            ServiceKey::Ai => {
                command.arg("--bind").arg(kind.address().to_string());
            }
            ServiceKey::Image => {
                command.env("ZIPEEK_IMAGE_BIND", kind.address().to_string());
            }
            ServiceKey::Speech => {
                command.env("ZIPEEK_SPEECH_PORT", kind.address().port().to_string());
            }
        }
        let mut registry = self.lock()?;
        if self.0.closing.load(Ordering::Acquire)
            || registry.epoch(kind) != epoch
            || registry.transition(kind) != Some(Transition::Starting)
        {
            return Err(ServiceError::StateTransition(
                "Service startup was superseded".into(),
            ));
        }
        command.stdin(Stdio::null());
        let output = OutputTail::attach(&mut command).map_err(|error| {
            ServiceError::ProcessFailure(format!("Cannot capture service output: {error}"))
        })?;
        let child = ContainedChild::spawn(command).map_err(|error| {
            ServiceError::ProcessFailure(format!(
                "Cannot launch {} ({}): {error}",
                kind.binary(),
                path.display()
            ))
        })?;
        let pid = child.id();
        registry.processes.insert(
            kind,
            ManagedProcess::spawned(
                child,
                model_path,
                path.clone(),
                output.clone(),
                lease.clone(),
            ),
        );
        drop(registry);

        let start = Instant::now();
        loop {
            {
                let mut registry = self.lock()?;
                if self.0.closing.load(Ordering::Acquire) || registry.epoch(kind) != epoch {
                    return Err(ServiceError::StateTransition(
                        "Service startup was superseded".into(),
                    ));
                }
                let Some(process) = registry.processes.get_mut(&kind) else {
                    return Err(ServiceError::ProcessFailure(
                        "Managed process disappeared during startup".into(),
                    ));
                };
                if let Some(exit) = process
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                {
                    registry.processes.remove(&kind);
                    return Err(ServiceError::ProcessFailure(output.describe_exit(format!(
                        "{} exited before readiness: {exit}{}\nExecutable: {}\nEndpoint: {}",
                        kind.binary(),
                        if kind.name() == "ai" {
                            " (configure a GGUF model in models/ai or ZIPEEK_AI_MODEL_PATH)"
                        } else if kind.name() == "image" {
                            " (SDXL requires model files in models/sdxl or ZIPEEK_IMAGE_MODEL_DIR and a working CUDA device)"
                        } else {
                            ""
                        },
                        path.display(),
                        kind.endpoint()
                    ))));
                }
            }
            let observed = self.observe_health(kind);
            let detail = match observed {
                Ok(observed)
                    if observed.is_ready_for(kind.kind())
                        && observed.identity.process_id == pid =>
                {
                    let claim_error = {
                        let _operation = self.operation_guard(kind)?;
                        {
                            let registry = self.lock()?;
                            if self.0.closing.load(Ordering::Acquire)
                                || registry.epoch(kind) != epoch
                            {
                                return Err(ServiceError::StateTransition(
                                    "Service startup was superseded".into(),
                                ));
                            }
                        }
                        match claim_spawned(kind, &observed.identity, &path, &lease) {
                            Ok(verified) => {
                                let mut registry = self.lock()?;
                                let process =
                                    registry.processes.get_mut(&kind).ok_or_else(|| {
                                        ServiceError::ProcessFailure(
                                            "Managed process disappeared during startup".into(),
                                        )
                                    })?;
                                if process.id() != pid
                                    || process
                                        .try_wait()
                                        .map_err(|error| {
                                            ServiceError::ProcessFailure(error.to_string())
                                        })?
                                        .is_some()
                                {
                                    return Err(ServiceError::ProcessFailure(
                                        "Managed process exited during acquisition".into(),
                                    ));
                                }
                                process
                                    .confirm(verified.identity)
                                    .map_err(|error| ServiceError::NotOwned(error.to_string()))?;
                                return Ok(());
                            }
                            Err(error) => error,
                        }
                    };
                    if !claim_error.retryable() {
                        self.terminate(kind, epoch)?;
                        return Err(ServiceError::NotOwned(claim_error.to_string()));
                    }
                    claim_error.to_string()
                }
                Ok(observed) => format!(
                    "Health reported PID {} and status {:?}; expected ready PID {pid}",
                    observed.identity.process_id, observed.status
                ),
                Err(error) => error.to_string(),
            };
            if start.elapsed() >= kind.startup_timeout() {
                self.terminate(kind, epoch)?;
                return Err(ServiceError::StartupTimeout(output.describe_exit(format!(
                    "{} did not become healthy at https://localhost:{}/health within {} seconds\nLast observation: {detail}\nExecutable: {}",
                    kind.binary(),
                    kind.address().port(),
                    kind.startup_timeout().as_secs(),
                    path.display()
                ))));
            }
            thread::sleep(STARTUP_INTERVAL);
        }
    }

    pub fn terminate(&self, kind: ServiceKey, epoch: u64) -> Result<(), ServiceError> {
        let _operation = self.operation_guard(kind)?;
        let process = {
            let mut registry = self.lock()?;
            if registry.epoch(kind) != epoch {
                return Err(ServiceError::StateTransition(
                    "Service termination was superseded".into(),
                ));
            }
            registry.processes.remove(&kind)
        };
        if let Some(mut process) = process {
            if let Err(error) = process.terminate(kind) {
                self.lock()?.processes.insert(kind, process);
                return Err(ServiceError::ProcessFailure(format!(
                    "Unable to terminate owned process: {error}"
                )));
            }
        }
        Ok(())
    }

    pub fn begin_shutdown(&self) {
        self.0.closing.store(true, Ordering::Release);
    }

    pub fn configure_models(
        &self,
        service: &str,
        paths: HashMap<String, PathBuf>,
    ) -> Result<(), ServiceError> {
        let service = ServiceKey::parse(service)?;
        let mut models = self
            .0
            .models
            .lock()
            .map_err(|_| ServiceError::RegistryUnavailable)?;
        models.retain(|variable, _| {
            !ModelSlot::ALL
                .into_iter()
                .any(|slot| slot.service() == service.name() && slot.variable() == variable)
        });
        models.extend(paths);
        Ok(())
    }

    pub fn allow_starts(&self) {
        self.0.closing.store(false, Ordering::Release);
    }

    pub fn shutdown(&self) -> Result<(), ServiceError> {
        self.begin_shutdown();
        let _operations = ServiceKey::ALL
            .into_iter()
            .map(|kind| self.operation_guard(kind))
            .collect::<Result<Vec<_>, _>>()?;
        let mut processes = {
            let mut registry = self.lock()?;
            registry.cancel_transitions();
            take(&mut registry.processes)
        };
        let mut failures = Vec::new();
        let stopped = thread::scope(|scope| {
            let workers: Vec<_> = processes
                .iter_mut()
                .map(|(kind, process)| {
                    let kind = *kind;
                    (kind, scope.spawn(move || process.terminate(kind)))
                })
                .collect();
            let mut stopped = Vec::new();
            for (kind, worker) in workers {
                match worker.join() {
                    Ok(Ok(())) => stopped.push(kind),
                    Ok(Err(error)) => failures.push(format!("{}: {error}", kind.name())),
                    Err(_) => failures.push(format!("{}: shutdown worker panicked", kind.name())),
                }
            }
            stopped
        });
        for kind in stopped {
            processes.remove(&kind);
        }
        self.lock()?.processes.extend(processes);
        if failures.is_empty() {
            Ok(())
        } else {
            Err(ServiceError::ProcessFailure(failures.join("; ")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::binary_candidates;
    use std::path::{Path, PathBuf};

    #[test]
    fn release_prefers_explicit_service_installation_to_bundled_binary() {
        let directory = Path::new("application");
        let installed = PathBuf::from("data/services/ai/zipeek-ai-server.exe");
        assert_eq!(
            binary_candidates(
                Some(directory),
                Some(installed.clone()),
                "zipeek-ai-server.exe",
                false,
            ),
            vec![installed, directory.join("zipeek-ai-server.exe")],
        );
    }

    #[test]
    fn development_preserves_checkout_binary_precedence() {
        let directory = Path::new("target/triple/debug");
        let installed = PathBuf::from("data/services/image/zipeek-image-server.exe");
        assert_eq!(
            binary_candidates(
                Some(directory),
                Some(installed.clone()),
                "zipeek-image-server.exe",
                true,
            ),
            vec![
                directory.join("zipeek-image-server.exe"),
                PathBuf::from("target/triple/release").join("zipeek-image-server.exe"),
                installed,
            ],
        );
    }

    #[test]
    fn release_falls_back_to_available_directory() {
        let directory = Path::new("application");
        let filename = "zipeek-tts-stt.exe";
        let installed = PathBuf::from("data/services/speech").join(filename);
        assert_eq!(
            binary_candidates(Some(directory), None, filename, false),
            vec![directory.join(filename)],
        );
        assert_eq!(
            binary_candidates(None, Some(installed.clone()), filename, false),
            vec![installed],
        );
        assert!(binary_candidates(None, None, filename, false).is_empty());
    }
}
