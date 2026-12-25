use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    process,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use serde::{Deserialize, Serialize};

use super::{
    NativeServices, ServiceError, ServiceStatus,
    registry::{ServiceKey, Transition},
};
use crate::downloads::NativeDownloads;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    start_all_services: bool,
}

struct Store {
    path: PathBuf,
    gate: Mutex<()>,
}

#[derive(Clone)]
pub struct ServiceStartupStore(Arc<Store>);

impl ServiceStartupStore {
    pub fn new(root: &Path) -> Self {
        Self(Arc::new(Store {
            path: root.join("service-startup.json"),
            gate: Mutex::new(()),
        }))
    }

    pub fn enabled(&self) -> io::Result<bool> {
        let _guard = self
            .0
            .gate
            .lock()
            .map_err(|_| io::Error::other("Service startup settings lock failed"))?;
        match fs::File::open(&self.0.path) {
            Ok(file) => {
                let mut bytes = Vec::new();
                file.take(4097).read_to_end(&mut bytes)?;
                if bytes.len() > 4096 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "Service startup settings exceed the size limit",
                    ));
                }
                serde_json::from_slice::<Settings>(&bytes)
                    .map(|settings| settings.start_all_services)
                    .map_err(|_| {
                        io::Error::new(ErrorKind::InvalidData, "Invalid service startup settings")
                    })
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    pub fn save(&self, enabled: bool) -> io::Result<bool> {
        static NEXT_SAVE: AtomicU64 = AtomicU64::new(0);
        let _guard = self
            .0
            .gate
            .lock()
            .map_err(|_| io::Error::other("Service startup settings lock failed"))?;
        let parent =
            self.0.path.parent().ok_or_else(|| {
                io::Error::other("Service startup settings directory unavailable")
            })?;
        fs::create_dir_all(parent)?;
        let temporary = parent.join(format!(
            ".service-startup-{}-{}.tmp",
            process::id(),
            NEXT_SAVE.fetch_add(1, Ordering::Relaxed)
        ));
        let bytes = serde_json::to_vec(&Settings {
            start_all_services: enabled,
        })?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, &self.0.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result.map(|()| enabled)
    }
}

struct ModelPreparation {
    services: NativeServices,
    kind: ServiceKey,
    epoch: u64,
}

impl ModelPreparation {
    fn begin(services: NativeServices, kind: ServiceKey) -> Result<Self, ServiceError> {
        let epoch = {
            let _operation = services.operation_guard(kind)?;
            let mut registry = services.lock()?;
            if services.0.closing.load(Ordering::Acquire) || registry.transitioning(kind) {
                return Err(ServiceError::StateTransition(
                    "Service startup is unavailable while closing or changing state".into(),
                ));
            }
            registry.failures.remove(&kind);
            registry.begin_transition(kind, Transition::ResolvingModels)
        };
        Ok(Self {
            services,
            kind,
            epoch,
        })
    }

    fn start(self, service: &str) -> Result<ServiceStatus, ServiceError> {
        self.services.start_resolved(service, Some(self.epoch))
    }
}

impl Drop for ModelPreparation {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.services.lock()
            && registry.epoch(self.kind) == self.epoch
            && registry.transition(self.kind) == Some(Transition::ResolvingModels)
        {
            registry.finish_transition(self.kind);
        }
    }
}

impl NativeServices {
    pub async fn start_configured(
        &self,
        downloads: NativeDownloads,
        service: String,
    ) -> Result<ServiceStatus, ServiceError> {
        if self.0.closing.load(Ordering::Acquire) {
            return Err(ServiceError::StateTransition("Zipeek is closing".into()));
        }
        let kind = ServiceKey::parse(&service)?;
        let existing = self.status(service.clone()).await?;
        if existing.healthy {
            return Ok(existing);
        }
        let services = self.clone();
        let preparation =
            tokio::task::spawn_blocking(move || ModelPreparation::begin(services, kind))
                .await
                .map_err(|error| ServiceError::TaskFailure(error.to_string()))??;
        let models = downloads
            .service_environment(service.clone(), || self.0.closing.load(Ordering::Acquire))
            .await
            .map_err(|error| {
                ServiceError::ProcessFailure(format!("Cannot resolve service models: {error}"))
            });
        if let Err(error) = models.and_then(|models| self.configure_models(&service, models)) {
            drop(preparation);
            let _ = self.record_start_preflight_failure(&service, &error);
            return Err(error);
        }
        tokio::task::spawn_blocking(move || preparation.start(&service))
            .await
            .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
    }
}

#[cfg(test)]
mod tests {
    use super::super::ServicePhase;
    use super::*;
    use std::{
        env,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn directory() -> PathBuf {
        env::temp_dir().join(format!(
            "zipeek-service-startup-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn defaults_off_and_persists_both_values_across_reopen() {
        let root = directory();
        let store = ServiceStartupStore::new(&root);
        assert!(!store.enabled().unwrap());
        assert!(!root.exists());
        assert!(store.save(true).unwrap());
        assert!(ServiceStartupStore::new(&root).enabled().unwrap());
        assert!(!store.save(false).unwrap());
        assert!(!ServiceStartupStore::new(&root).enabled().unwrap());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn malformed_settings_never_enable_services_and_can_be_replaced() {
        let root = directory();
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("service-startup.json"),
            br#"{"start_all_services":"yes"}"#,
        )
        .unwrap();
        let store = ServiceStartupStore::new(&root);
        assert_eq!(store.enabled().unwrap_err().kind(), ErrorKind::InvalidData);
        assert!(!store.save(false).unwrap());
        assert!(!store.enabled().unwrap());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn oversized_preferences_and_failed_publication_are_explicit() {
        let root = directory();
        fs::create_dir_all(&root).unwrap();
        let path = root.join("service-startup.json");
        fs::write(&path, vec![b' '; 4097]).unwrap();
        let store = ServiceStartupStore::new(&root);
        assert_eq!(store.enabled().unwrap_err().kind(), ErrorKind::InvalidData);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(store.save(true).is_err());
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn closing_host_rejects_configured_starts_before_model_resolution() {
        let root = directory();
        let downloads = NativeDownloads::new(root.clone()).unwrap();
        let services = NativeServices::default();
        services.0.closing.store(true, Ordering::Release);
        assert!(matches!(
            services.start_configured(downloads, "speech".into()).await,
            Err(ServiceError::StateTransition(_))
        ));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn model_preparation_is_visible_and_abandoned_requests_clear_the_transition() {
        let services = NativeServices::default();
        let kind = ServiceKey::Speech;
        let epoch = services
            .lock()
            .unwrap()
            .begin_transition(kind, Transition::ResolvingModels);
        let preparation = ModelPreparation {
            services: services.clone(),
            kind,
            epoch,
        };
        let status = services.status_blocking("speech").unwrap();
        assert_eq!(status.phase, ServicePhase::Starting);
        assert_eq!(
            status.message,
            "Waiting for model access and resolving configured models"
        );
        assert!(!status.running);
        drop(preparation);
        assert_eq!(services.lock().unwrap().transition(kind), None);
    }

    #[test]
    fn abandoned_model_preparation_cannot_clear_a_newer_start() {
        let services = NativeServices::default();
        let kind = ServiceKey::Speech;
        let epoch = services
            .lock()
            .unwrap()
            .begin_transition(kind, Transition::ResolvingModels);
        let preparation = ModelPreparation {
            services: services.clone(),
            kind,
            epoch,
        };
        let next = services
            .lock()
            .unwrap()
            .begin_transition(kind, Transition::Starting);
        drop(preparation);
        let registry = services.lock().unwrap();
        assert_eq!(registry.epoch(kind), next);
        assert_eq!(registry.transition(kind), Some(Transition::Starting));
    }
}
