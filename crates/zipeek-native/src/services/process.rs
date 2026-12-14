use super::{
    NativeServices, ServiceError,
    health::HEALTH_TIMEOUT,
    managed_child::ContainedChild,
    output::OutputTail,
    ownership,
    registry::{ManagedChild, ManagedProcess, ServiceKey, Transition},
};
use crate::downloads::catalog::ModelSlot;
use zipeek_local_tls::CertificateDirectory;
use std::collections::HashMap;
use std::{
    env,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

const STARTUP_INTERVAL: Duration = Duration::from_millis(200);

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
        let candidates = binary_candidates(
            host_directory,
            installed,
            &filename,
            cfg!(debug_assertions),
        );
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
        let path = self.binary_path(kind)?;
        if !path.is_file() {
            return Err(ServiceError::ExecutableMissing(format!(
                "Executable missing: {}. Build release services for development, install the service for production, or set {}.",
                path.display(),
                kind.override_variable()
            )));
        }
        let certificates = CertificateDirectory::services()
            .map_err(|error| ServiceError::ProcessFailure(format!("Cannot locate service TLS certificates: {error}")))?;
        certificates.prepare()
            .map_err(|error| ServiceError::ProcessFailure(format!("Cannot prepare service TLS certificates: {error}")))?;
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
        if self.0.closing.load(Ordering::Acquire) || registry.epoch(kind) != epoch || registry.transition(kind) != Some(Transition::Starting) {
            return Err(ServiceError::StateTransition("Service startup was superseded".into()));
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
        if let Err(error) = ownership::remember(kind, child.id(), &path) {
            let mut child = ManagedChild::Spawned(child);
            if let Err(cleanup) = child.kill().and_then(|_| child.wait()) {
                eprintln!(
                    "Unable to clean up unregistered {} process: {cleanup}",
                    kind.name()
                );
            }
            return Err(ServiceError::ProcessFailure(format!(
                "Cannot register managed process ownership: {error}"
            )));
        }
        registry.processes.insert(
            kind,
            ManagedProcess {
                child: ManagedChild::Spawned(child),
                model_path,
                executable: Some(path.clone()),
                output: output.clone(),
            },
        );
        drop(registry);

        let start = Instant::now();
        loop {
            {
                let mut registry = self.lock()?;
                if self.0.closing.load(Ordering::Acquire) || registry.epoch(kind) != epoch {
                    return Err(ServiceError::StateTransition("Service startup was superseded".into()));
                }
                let Some(process) = registry.processes.get_mut(&kind) else {
                    return Err(ServiceError::ProcessFailure(
                        "Managed process disappeared during startup".into(),
                    ));
                };
                if let Some(exit) = process
                    .child
                    .try_wait()
                    .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                {
                    registry.processes.remove(&kind);
                    ownership::forget(kind);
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
            if self.health_ready(kind) {
                let registry = self.lock()?;
                if self.0.closing.load(Ordering::Acquire) || registry.epoch(kind) != epoch {
                    return Err(ServiceError::StateTransition("Service startup was superseded".into()));
                }
                return Ok(());
            }
            if start.elapsed() >= kind.startup_timeout() {
                self.terminate(kind, epoch)?;
                return Err(ServiceError::StartupTimeout(output.describe_exit(format!(
                    "{} did not become healthy at https://localhost:{}/health within {} seconds\nExecutable: {}",
                    kind.binary(),
                    kind.address().port(),
                    kind.startup_timeout().as_secs(),
                    path.display()
                ))));
            }
            thread::sleep(STARTUP_INTERVAL);
        }
    }

    pub(super) fn terminate(&self, kind: ServiceKey, epoch: u64) -> Result<(), ServiceError> {
        let mut registry = self.lock()?;
        if registry.epoch(kind) != epoch {
            return Err(ServiceError::StateTransition("Service termination was superseded".into()));
        }
        if let Some(process) = registry.processes.get_mut(&kind) {
            if process
                .child
                .try_wait()
                .map_err(|error| ServiceError::ProcessFailure(error.to_string()))?
                .is_none()
            {
                process.child.kill().map_err(|error| {
                    ServiceError::ProcessFailure(format!(
                        "Unable to terminate owned process: {error}"
                    ))
                })?;
            }
            process.child.wait().map_err(|error| {
                ServiceError::ProcessFailure(format!("Unable to reap owned process: {error}"))
            })?;
            registry.processes.remove(&kind);
            ownership::forget(kind);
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
        let mut registry = self.lock()?;
        registry.cancel_transitions();
        let mut failures = Vec::new();
        for process in registry.processes.values_mut() {
            match process.child.try_wait() {
                Ok(Some(_)) => {}
                Ok(None) => {
                    if let Err(error) = process.child.kill() {
                        failures.push(error.to_string());
                    }
                }
                Err(error) => failures.push(error.to_string()),
            }
        }
        for process in registry.processes.values_mut() {
            if let Err(error) = process.child.wait() {
                failures.push(error.to_string());
            }
        }
        registry.processes.retain(|kind, process| {
            let finished = matches!(process.child.try_wait(), Ok(Some(_)));
            if finished {
                ownership::forget(*kind);
            }
            !finished
        });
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
