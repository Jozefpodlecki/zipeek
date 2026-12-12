use crate::shutdown::ShutdownPhase;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri_plugin_updater::Error;
use tokio::sync::Notify;
use zipeek_native::database::NativeDatabase;
use zipeek_native::downloads::{catalog::https_url, storage};
#[cfg(debug_assertions)]
use zipeek_native::refinement::NativeRefinement;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::shutdown::Shutdown;
use zipeek_native::{multiplayer::NativeMultiplayer, services::NativeServices};

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdatePhase {
    Unconfigured,
    Idle,
    Checking,
    Current,
    Available,
    Downloading,
    Verifying,
    Ready,
    Preparing,
    Installing,
    Failed,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateFailureStage {
    Manifest,
    Download,
    Verification,
    Preparation,
    Installation,
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateFailureKind {
    Configuration,
    Connection,
    Timeout,
    HttpResponse,
    Authentication,
    InvalidMetadata,
    UnsupportedPlatform,
    ManifestUnavailable,
    Signature,
    Transport,
    Other,
}

#[derive(Clone, Serialize)]
pub struct UpdateStatus {
    pub phase: UpdatePhase,
    pub current: String,
    pub version: Option<String>,
    pub notes: Option<String>,
    pub received: u64,
    pub total: Option<u64>,
    pub error: Option<String>,
    pub failure_stage: Option<UpdateFailureStage>,
    pub failure_kind: Option<UpdateFailureKind>,
    pub http_status: Option<u16>,
    pub server_origin: Option<String>,
    pub ready: bool,
}

struct Inner {
    status: UpdateStatus,
    update: Option<Update>,
    bytes: Option<Vec<u8>>,
    busy: bool,
}

#[derive(Clone)]
pub struct NativeUpdates(Arc<Mutex<Inner>>);

impl NativeUpdates {
    pub fn new(app: &AppHandle) -> Self {
        Self(Arc::new(Mutex::new(Inner {
            status: UpdateStatus {
                phase: if configuration(app).is_some() {
                    UpdatePhase::Idle
                } else {
                    UpdatePhase::Unconfigured
                },
                current: app.package_info().version.to_string(),
                version: None,
                notes: None,
                received: 0,
                total: None,
                error: None,
                failure_stage: None,
                failure_kind: None,
                http_status: None,
                server_origin: None,
                ready: false,
            },
            update: None,
            bytes: None,
            busy: false,
        })))
    }

    fn mutate(&self, action: impl FnOnce(&mut Inner)) {
        if let Ok(mut inner) = self.0.lock() {
            action(&mut inner);
        }
    }

    fn begin(&self, phase: UpdatePhase) -> Result<(), String> {
        let mut inner = self.0.lock().map_err(|_| "Update state unavailable")?;
        if inner.busy {
            return Err("An update operation is already running".into());
        }
        if matches!(phase, UpdatePhase::Downloading) && inner.update.is_none() {
            return Err("Check for an update first".into());
        }
        if phase == UpdatePhase::Preparing && (inner.bytes.is_none() || inner.update.is_none()) {
            return Err("Download and verify the update first".into());
        }
        inner.busy = true;
        inner.status.phase = phase;
        inner.status.error = None;
        inner.status.failure_stage = None;
        inner.status.failure_kind = None;
        inner.status.http_status = None;
        Ok(())
    }

    fn finish(&self, result: Result<(), String>) {
        self.mutate(|inner| {
            inner.busy = false;
            if let Err(error) = result {
                inner.status.failure_stage = Some(match inner.status.phase {
                    UpdatePhase::Checking => UpdateFailureStage::Manifest,
                    UpdatePhase::Downloading => UpdateFailureStage::Download,
                    UpdatePhase::Verifying => UpdateFailureStage::Verification,
                    UpdatePhase::Preparing => UpdateFailureStage::Preparation,
                    UpdatePhase::Installing => UpdateFailureStage::Installation,
                    _ => UpdateFailureStage::Unknown,
                });
                inner.status.phase = UpdatePhase::Failed;
                inner.status.error = Some(error);
            }
        });
    }

    fn plugin_failure(&self, error: tauri_plugin_updater::Error) -> String {
        let (kind, http_status) = classify_plugin_error(&error);
        self.mutate(|inner| {
            inner.status.failure_kind = Some(kind);
            inner.status.http_status = http_status;
        });
        match error {
            tauri_plugin_updater::Error::Reqwest(error) => error.without_url().to_string(),
            other => other.to_string(),
        }
    }

    async fn check(&self, app: AppHandle) -> Result<(), String> {
        let Some((endpoint, pubkey)) = configuration(&app) else {
            self.mutate(|inner| {
                inner.status.phase = UpdatePhase::Unconfigured;
                inner.update = None;
                inner.bytes = None;
            });
            return Ok(());
        };
        let endpoint = https_url(&endpoint).map_err(|error| {
            self.mutate(|inner| inner.status.failure_kind = Some(UpdateFailureKind::Configuration));
            error.to_string()
        })?;
        self.mutate(|inner| {
            inner.status.server_origin = Some(endpoint.origin().ascii_serialization())
        });
        let updater = app
            .updater_builder()
            .endpoints(vec![endpoint])
            .map_err(|error| self.plugin_failure(error))?
            .pubkey(pubkey)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|error| self.plugin_failure(error))?;
        let update = updater
            .check()
            .await
            .map_err(|error| self.plugin_failure(error))?;
        if let Some(update) = &update {
            https_url(update.download_url.as_str()).map_err(|e| e.to_string())?;
        }
        self.mutate(|inner| {
            inner.bytes = None;
            inner.status.received = 0;
            inner.status.total = None;
            inner.status.version = update.as_ref().map(|u| u.version.clone());
            inner.status.notes = update
                .as_ref()
                .and_then(|u| u.body.clone())
                .map(|notes| notes.chars().take(4000).collect());
            inner.status.phase = if update.is_some() {
                UpdatePhase::Available
            } else {
                UpdatePhase::Current
            };
            inner.update = update;
        });
        Ok(())
    }

    async fn download(&self, app: AppHandle) -> Result<(), String> {
        let root = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
        let _lock = storage::lock(&root).map_err(|e| e.to_string())?;
        let update = self
            .0
            .lock()
            .map_err(|_| "Update state unavailable")?
            .update
            .clone()
            .ok_or("No available update")?;
        let progress = self.clone();
        let verifying = self.clone();
        let too_large = Arc::new(Notify::new());
        let oversized = too_large.clone();
        self.mutate(|inner| {
            inner.status.received = 0;
            inner.status.total = None;
        });
        let download = update.download(
            move |length, total| {
                progress.mutate(|inner| {
                    inner.status.received = inner.status.received.saturating_add(length as u64);
                    inner.status.total = total;
                    if inner.status.received > 2 * 1024 * 1024 * 1024
                        || total.is_some_and(|n| n > 2 * 1024 * 1024 * 1024)
                    {
                        oversized.notify_one();
                    }
                });
            },
            move || verifying.mutate(|inner| inner.status.phase = UpdatePhase::Verifying),
        );
        let bytes = tokio::select! {
            result = download => result.map_err(|error| self.plugin_failure(error))?,
            _ = too_large.notified() => return Err("The update exceeds the maximum supported installer size".into()),
        };
        self.mutate(|inner| {
            inner.bytes = Some(bytes);
            inner.status.phase = UpdatePhase::Ready;
        });
        Ok(())
    }

    async fn install(&self, app: AppHandle) -> Result<(), String> {
        let root = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
        let mut operation = Some(storage::lock(&root).map_err(|e| e.to_string())?);
        app.state::<Shutdown>().begin_install()?;
        let services = app.state::<NativeServices>().inner().clone();
        services.begin_shutdown();
        let multiplayer = app.state::<NativeMultiplayer>().inner().clone();
        #[cfg(debug_assertions)]
        let refinement = app.state::<NativeRefinement>().inner().clone();
        #[cfg(debug_assertions)]
        refinement.begin_shutdown();
        let mut cleanup_pending = false;
        let result = async {
            tokio::time::timeout(Duration::from_secs(10), multiplayer.close_room()).await
                .map_err(|_| "Closing multiplayer timed out")?.map_err(|e| e.to_string())?;
            let worker_services = services.clone();
            #[cfg(debug_assertions)]
            let worker_refinement = refinement.clone();
            let mut worker = tauri::async_runtime::spawn_blocking(move || {
                #[cfg(debug_assertions)]
                worker_refinement.wait_stopped();
                worker_services.shutdown()
            });
            let cleanup = match tokio::time::timeout(Duration::from_secs(10), &mut worker).await {
                Ok(result) => result,
                Err(_) => {
                    cleanup_pending = true;
                    let operation = operation.take();
                    let app = app.clone();
                    let services = services.clone();
                    tauri::async_runtime::spawn(async move {
                        let _operation = operation;
                        let _ = worker.await;
                        if app.state::<Shutdown>().phase() == ShutdownPhase::Idle {
                            services.allow_starts();
                            #[cfg(debug_assertions)]
                            app.state::<NativeRefinement>().allow_starts();
                        }
                    });
                    return Err("Stopping local services timed out. Retry installation after checking the services.".to_owned());
                }
            };
            cleanup.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
            tokio::time::timeout(Duration::from_secs(30), app.state::<NativeDatabase>().checkpoint()).await
                .map_err(|_| "Saving learning data timed out. Installation was stopped.".to_owned())?
                .map_err(|e| e.to_string())?;
            let (update, bytes) = {
                let mut inner = self.0.lock().map_err(|_| "Update state unavailable")?;
                (inner.update.clone().ok_or("No available update")?, inner.bytes.take().ok_or("No verified update download")?)
            };
            self.mutate(|inner| inner.status.phase = UpdatePhase::Installing);
            let result = tauri::async_runtime::spawn_blocking(move || {
                let result = update.install(&bytes).map_err(|e| e.to_string());
                (result, bytes)
            }).await.map_err(|e| e.to_string())?;
            if let Err(error) = result.0 {
                self.mutate(|inner| inner.bytes = Some(result.1));
                return Err(error);
            }
            #[cfg(not(windows))]
            app.restart();
            Ok(())
        }.await;
        if result.is_err() {
            if !cleanup_pending {
                services.allow_starts();
                #[cfg(debug_assertions)]
                refinement.allow_starts();
            }
            app.state::<Shutdown>().end_install();
        }
        result
    }
}

fn classify_plugin_error(error: &tauri_plugin_updater::Error) -> (UpdateFailureKind, Option<u16>) {
    match error {
        Error::EmptyEndpoints | Error::UrlParse(_) | Error::InsecureTransportProtocol => {
            (UpdateFailureKind::Configuration, None)
        }
        Error::Reqwest(error) => {
            if error.is_timeout() {
                return (UpdateFailureKind::Timeout, None);
            }
            if error.is_connect() {
                return (UpdateFailureKind::Connection, None);
            }
            if let Some(status) = error.status() {
                let code = status.as_u16();
                return (
                    if matches!(code, 401 | 403) {
                        UpdateFailureKind::Authentication
                    } else {
                        UpdateFailureKind::HttpResponse
                    },
                    Some(code),
                );
            }
            if error.is_decode() {
                return (UpdateFailureKind::InvalidMetadata, None);
            }
            (UpdateFailureKind::Transport, None)
        }
        Error::ReleaseNotFound => (UpdateFailureKind::ManifestUnavailable, None),
        Error::Serialization(_) | Error::Semver(_) | Error::InvalidUpdaterFormat => {
            (UpdateFailureKind::InvalidMetadata, None)
        }
        Error::UnsupportedArch
        | Error::UnsupportedOs
        | Error::TargetNotFound(_)
        | Error::TargetsNotFound(_) => (UpdateFailureKind::UnsupportedPlatform, None),
        Error::AuthenticationFailed => (UpdateFailureKind::Authentication, None),
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => (UpdateFailureKind::Signature, None),
        Error::Network(_) => (UpdateFailureKind::Transport, None),
        _ => (UpdateFailureKind::Other, None),
    }
}

fn configuration(app: &AppHandle) -> Option<(String, String)> {
    let config = app.config();
    let plugin = config.plugins.0.get("updater");
    let endpoint = option_env!("ZIPEEK_UPDATER_ENDPOINT")
        .map(str::to_owned)
        .or_else(|| {
            plugin?
                .get("endpoints")?
                .as_array()?
                .first()?
                .as_str()
                .map(str::to_owned)
        });
    let pubkey = option_env!("ZIPEEK_UPDATER_PUBKEY")
        .map(str::to_owned)
        .or_else(|| plugin?.get("pubkey")?.as_str().map(str::to_owned));
    match (endpoint, pubkey) {
        (Some(endpoint), Some(pubkey))
            if !endpoint.trim().is_empty() && !pubkey.trim().is_empty() =>
        {
            Some((endpoint, pubkey))
        }
        _ => None,
    }
}

#[tauri::command]
pub fn update_status(updates: State<'_, NativeUpdates>) -> Result<UpdateStatus, String> {
    let inner = updates.0.lock().map_err(|_| "Update state unavailable")?;
    let mut status = inner.status.clone();
    status.ready = inner.bytes.is_some();
    Ok(status)
}

#[tauri::command]
pub fn update_check(app: AppHandle, updates: State<'_, NativeUpdates>) -> Result<(), String> {
    updates.begin(UpdatePhase::Checking)?;
    let updates = updates.inner().clone();
    tauri::async_runtime::spawn(async move {
        let result = updates.check(app).await;
        updates.finish(result);
    });
    Ok(())
}

#[tauri::command]
pub fn update_download(app: AppHandle, updates: State<'_, NativeUpdates>) -> Result<(), String> {
    updates.begin(UpdatePhase::Downloading)?;
    let updates = updates.inner().clone();
    tauri::async_runtime::spawn(async move {
        let result = updates.download(app).await;
        updates.finish(result);
    });
    Ok(())
}

#[tauri::command]
pub fn update_install(app: AppHandle, updates: State<'_, NativeUpdates>) -> Result<(), String> {
    updates.begin(UpdatePhase::Preparing)?;
    let updates = updates.inner().clone();
    tauri::async_runtime::spawn(async move {
        let result = updates.install(app).await;
        updates.finish(result);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn updates() -> NativeUpdates {
        NativeUpdates(Arc::new(Mutex::new(Inner {
            status: UpdateStatus {
                phase: UpdatePhase::Idle,
                current: "0.1.0".into(),
                version: None,
                notes: None,
                received: 0,
                total: None,
                error: None,
                failure_stage: None,
                failure_kind: None,
                http_status: None,
                server_origin: None,
                ready: false,
            },
            update: None,
            bytes: None,
            busy: false,
        })))
    }

    #[test]
    fn rejects_duplicate_checks_and_unverified_installation() {
        let updates = updates();
        assert!(updates.begin(UpdatePhase::Preparing).is_err());
        assert!(updates.begin(UpdatePhase::Downloading).is_err());
        updates.begin(UpdatePhase::Checking).unwrap();
        assert!(updates.begin(UpdatePhase::Checking).is_err());
        updates.finish(Err("offline".into()));
        let inner = updates.0.lock().unwrap();
        assert!(!inner.busy);
        assert_eq!(inner.status.phase, UpdatePhase::Failed);
        assert_eq!(inner.status.error.as_deref(), Some("offline"));
        assert_eq!(
            inner.status.failure_stage,
            Some(UpdateFailureStage::Manifest)
        );
    }

    #[test]
    fn ambiguous_manifest_failure_is_not_reported_as_connection_failure() {
        assert_eq!(
            classify_plugin_error(&tauri_plugin_updater::Error::ReleaseNotFound),
            (UpdateFailureKind::ManifestUnavailable, None)
        );
        assert_eq!(
            classify_plugin_error(&tauri_plugin_updater::Error::UnsupportedOs),
            (UpdateFailureKind::UnsupportedPlatform, None)
        );
    }

    #[test]
    fn installation_and_close_ownership_are_mutually_exclusive() {
        let shutdown = Shutdown::default();
        shutdown.begin_install().unwrap();
        assert!(shutdown.begin_install().is_err());
        shutdown.end_install();
        shutdown.begin_install().unwrap();
    }
}
