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

use super::{NativeServices, ServiceError, ServiceStatus};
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

impl NativeServices {
    pub async fn start_configured(
        &self,
        downloads: NativeDownloads,
        service: String,
    ) -> Result<ServiceStatus, ServiceError> {
        if self.0.closing.load(Ordering::Acquire) {
            return Err(ServiceError::StateTransition("Zipeek is closing".into()));
        }
        let model_service = service.clone();
        let models = tokio::task::spawn_blocking(move || downloads.environment(&model_service))
            .await
            .map_err(|error| {
                ServiceError::TaskFailure(format!("Cannot resolve service models: {error}"))
            })
            .and_then(|result| {
                result.map_err(|error| {
                    ServiceError::ProcessFailure(format!("Cannot resolve service models: {error}"))
                })
            });
        if let Err(error) = models.and_then(|models| self.configure_models(&service, models)) {
            let _ = self.record_start_preflight_failure(&service, &error);
            return Err(error);
        }
        self.start(service).await
    }
}

#[cfg(test)]
mod tests {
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
}
