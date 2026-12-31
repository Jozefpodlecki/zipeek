use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use zipeek_application::{preferences::preference_changes, runtime::*};
use zipeek_native::preferences::NativePreferences;

#[derive(Default)]
struct Registry {
    windows: BTreeMap<String, Option<WindowGeometry>>,
    next: u64,
    revision: u64,
    session: Option<SessionOwner>,
    maintenance: Option<MaintenanceStatus>,
    closing: bool,
    pending_close: Option<String>,
    operations: Arc<tokio::sync::RwLock<()>>,
    audio_clients: std::collections::BTreeSet<String>,
    audio_waiting: std::collections::BTreeSet<String>,
    audio_sequence: u64,
    audio_owner: Option<String>,
    audio_notify: Arc<tokio::sync::Notify>,
    confirming_close: bool,
    history_cleanup: bool,
    geometry_jobs: Arc<Mutex<()>>,
}

struct SessionOwner {
    window: String,
    id: String,
    token: u64,
}

#[derive(Clone)]
pub struct ApplicationWindows {
    app: AppHandle,
    registry: Arc<Mutex<Registry>>,
}

impl ApplicationWindows {
    pub fn new(app: AppHandle) -> Result<Self, String> {
        let windows = Self {
            app,
            registry: Arc::new(Mutex::new(Registry::default())),
        };
        windows.initialize()?;
        Ok(windows)
    }
    fn initialize(&self) -> Result<(), String> {
        let app = &self.app;
        self.registry
            .lock()
            .map_err(|_| "Window registry unavailable")?
            .windows
            .insert("main".into(), None);
        if let Some(geometry) = app
            .state::<NativePreferences>()
            .read()?
            .preferences
            .primary_geometry
            && let Some(window) = app.get_webview_window("main")
        {
            window.unmaximize().map_err(|error| error.to_string())?;
            window
                .set_size(LogicalSize::new(
                    geometry.width.clamp(480, 8192),
                    geometry.height.clamp(360, 8192),
                ))
                .map_err(|error| error.to_string())?;
            place(&window, geometry.x, geometry.y)?;
            if geometry.maximized {
                window.maximize().map_err(|error| error.to_string())?;
            }
            self.registry
                .lock()
                .map_err(|_| "Window registry unavailable")?
                .windows
                .insert("main".into(), Some(geometry));
        }
        Ok(())
    }

    pub fn connect_audio(&self, label: &str) -> Result<(), String> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if !registry.windows.contains_key(label) {
            return Err("Unknown audio window".into());
        }
        registry.audio_clients.insert(label.into());
        Ok(())
    }

    pub fn acknowledge_audio(&self, label: &str, sequence: u64) -> Result<(), String> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if registry.audio_sequence == sequence {
            registry.audio_waiting.remove(label);
            registry.audio_notify.notify_waiters();
        }
        Ok(())
    }

    pub fn audio_is_current(&self, label: &str, sequence: u64) -> Result<bool, String> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        Ok(!registry.closing
            && registry.windows.contains_key(label)
            && registry.audio_sequence == sequence
            && registry.audio_owner.as_deref() == Some(label))
    }

    pub async fn reserve_audio(&self, label: &str) -> Result<Option<u64>, String> {
        let (sequence, waiting, notify) = {
            let mut registry = self
                .registry
                .lock()
                .map_err(|_| "Window registry unavailable")?;
            if registry.closing || !registry.audio_clients.contains(label) {
                return Err("Playback window is unavailable".into());
            }
            registry.next = registry
                .next
                .checked_add(1)
                .ok_or("Playback identity exhausted")?;
            registry.audio_sequence = registry.next;
            registry.audio_owner = Some(label.into());
            registry.audio_waiting = registry
                .audio_clients
                .iter()
                .filter(|client| client.as_str() != label)
                .cloned()
                .collect();
            registry.audio_notify.notify_waiters();
            (
                registry.audio_sequence,
                registry.audio_waiting.clone(),
                registry.audio_notify.clone(),
            )
        };
        for window in waiting {
            self.app
                .emit_to(window, "zipeek-audio-superseded", sequence)
                .map_err(|error| error.to_string())?;
        }
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                let changed = notify.notified();
                {
                    let registry = self
                        .registry
                        .lock()
                        .map_err(|_| "Window registry unavailable")?;
                    if registry.audio_sequence != sequence
                        || registry.audio_owner.as_deref() != Some(label)
                        || !registry.windows.contains_key(label)
                        || registry.closing
                    {
                        return Ok(None);
                    }
                    if registry.audio_waiting.is_empty() {
                        return Ok(Some(sequence));
                    }
                }
                changed.await;
            }
        })
        .await
        .map_err(|_| "Another window did not acknowledge stopping playback".to_owned())?
    }

    pub async fn operation(&self) -> Result<tokio::sync::OwnedRwLockReadGuard<()>, String> {
        let gate = {
            let registry = self
                .registry
                .lock()
                .map_err(|_| "Window registry unavailable")?;
            if registry.maintenance.is_some() || registry.closing {
                return Err("Application maintenance or shutdown is in progress".into());
            }
            registry.operations.clone()
        };
        let guard = gate.read_owned().await;
        let registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if registry.maintenance.is_some() || registry.closing {
            return Err("Application maintenance or shutdown is in progress".into());
        }
        Ok(guard)
    }

    pub async fn history_cleanup_access(&self) -> Result<Option<HistoryCleanupAccess>, String> {
        let access = self.operation().await?;
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if registry.session.is_some()
            || registry.history_cleanup
            || registry.pending_close.is_some()
        {
            return Ok(None);
        }
        registry.history_cleanup = true;
        Ok(Some(HistoryCleanupAccess {
            windows: self.clone(),
            _access: access,
        }))
    }

    pub async fn maintain(&self, operation: &str) -> Result<MaintenanceOperation, String> {
        let gate = {
            let mut registry = self
                .registry
                .lock()
                .map_err(|_| "Window registry unavailable")?;
            if registry.session.is_some() {
                return Err("Finish or explicitly exit the active practice session before maintaining application data".into());
            }
            if registry.closing
                || registry.pending_close.is_some()
                || registry
                    .maintenance
                    .as_ref()
                    .is_some_and(|phase| phase.phase != MaintenancePhase::Recovery)
            {
                return Err("Another maintenance or shutdown operation is in progress".into());
            }
            registry.maintenance = Some(MaintenanceStatus {
                phase: MaintenancePhase::Preparing,
                description: format!("Preparing: {operation}"),
            });
            registry.operations.clone()
        };
        self.publish();
        let access = gate.write_owned().await;
        self.registry
            .lock()
            .map_err(|_| "Window registry unavailable")?
            .maintenance = Some(MaintenanceStatus {
            phase: MaintenancePhase::Running,
            description: format!("Maintaining: {operation}"),
        });
        self.publish();
        Ok(MaintenanceOperation {
            windows: self.clone(),
            access: Some(access),
            complete: false,
        })
    }

    pub fn status(&self, label: &str) -> Result<ApplicationWindowStatus, String> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if !registry.windows.contains_key(label) {
            return Err("Application window is not registered".into());
        }
        Ok(ApplicationWindowStatus {
            revision: registry.revision,
            primary: label == "main",
            secondary_count: registry.windows.len().saturating_sub(1),
            session_owner: registry.session.as_ref().map(|owner| owner.window.clone()),
            session_id: registry.session.as_ref().map(|owner| owner.id.clone()),
            maintenance: registry.maintenance.clone(),
            closing: registry.closing,
            command_key: cfg!(target_os = "macos"),
            new_window_shortcut: if cfg!(target_os = "macos") {
                "Cmd+N"
            } else {
                "Ctrl+N"
            }
            .into(),
        })
    }

    pub fn publish(&self) {
        let app = &self.app;
        let labels = match self.registry.lock() {
            Ok(mut registry) => {
                registry.revision = registry.revision.saturating_add(1);
                registry.windows.keys().cloned().collect::<Vec<_>>()
            }
            Err(_) => return,
        };
        for label in labels {
            if let Ok(status) = self.status(&label)
                && let Err(error) = app.emit_to(label, "zipeek-application-windows", status)
            {
                tracing::error!(event="window_notification_failed", %error);
            }
        }
    }

    pub fn connected(&self, label: &str) -> Result<(), String> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if !registry.windows.contains_key(label) {
            return Err("Unknown application window".into());
        }
        registry.audio_clients.remove(label);
        registry.audio_waiting.remove(label);
        registry.audio_notify.notify_waiters();
        drop(registry);
        self.publish();
        Ok(())
    }

    pub async fn open(&self, origin: &WebviewWindow) -> Result<(), String> {
        let windows = self.clone();
        let origin = origin.clone();
        tauri::async_runtime::spawn_blocking(move || windows.open_blocking(&origin))
            .await
            .map_err(|error| error.to_string())?
    }

    fn open_blocking(&self, origin: &WebviewWindow) -> Result<(), String> {
        let app = &self.app;
        let scale = origin.scale_factor().map_err(|error| error.to_string())?;
        let size = origin
            .inner_size()
            .map_err(|error| error.to_string())?
            .to_logical::<u32>(scale);
        let position = origin.outer_position().map_err(|error| error.to_string())?;
        let (label, geometry) = {
            let mut registry = self
                .registry
                .lock()
                .map_err(|_| "Window registry unavailable")?;
            if registry.closing
                || registry.confirming_close
                || registry.pending_close.is_some()
                || registry.maintenance.is_some()
            {
                return Err("Window creation is unavailable while the application is closing or maintaining data".into());
            }
            let saved = registry
                .windows
                .get(origin.label())
                .ok_or("Unknown originating window")?
                .clone();
            registry.next = registry
                .next
                .checked_add(1)
                .ok_or("Window identity exhausted")?;
            let label = format!("secondary-{}", registry.next);
            registry.windows.insert(label.clone(), saved.clone());
            (label, saved)
        };
        let (width, height) = geometry
            .map(|geometry| (geometry.width, geometry.height))
            .unwrap_or((size.width.min(1000), size.height.min(700)));
        let result = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
            .title("Zipeek")
            .inner_size(f64::from(width.max(480)), f64::from(height.max(360)))
            .min_inner_size(480.0, 360.0)
            .visible(false)
            .build()
            .map_err(|error| error.to_string());
        match result {
            Ok(window) => {
                if let Err(error) = place(
                    &window,
                    position.x.saturating_add(32),
                    position.y.saturating_add(32),
                ) {
                    let _ = window.destroy();
                    self.closed(&label);
                    return Err(error);
                }
                self.publish();
                Ok(())
            }
            Err(error) => {
                self.closed(&label);
                Err(error)
            }
        }
    }

    pub fn acquire(&self, window: &str, id: String) -> Result<SessionAdmission, String> {
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err("Invalid session identity".into());
        }
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if !registry.windows.contains_key(window)
            || registry.history_cleanup
            || registry.closing
            || registry.pending_close.is_some()
            || registry.maintenance.is_some()
        {
            return Err(
                "Practice is unavailable during application maintenance or shutdown".into(),
            );
        }
        if registry
            .session
            .as_ref()
            .is_some_and(|owner| owner.window != window || owner.id != id)
        {
            return Ok(SessionAdmission::Conflict);
        }
        registry.next = registry
            .next
            .checked_add(1)
            .ok_or("Session ownership identity exhausted")?;
        let token = registry.next;
        registry.session = Some(SessionOwner {
            window: window.into(),
            id,
            token,
        });
        drop(registry);
        self.publish();
        Ok(SessionAdmission::Acquired { token })
    }

    pub fn can_mutate_session(
        &self,
        window: &str,
        id: &str,
        token: Option<u64>,
    ) -> Result<bool, String> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        Ok(!registry.closing
            && registry.maintenance.is_none()
            && registry.windows.contains_key(window)
            && registry.session.as_ref().is_none_or(|owner| {
                owner.window == window && owner.id == id && Some(owner.token) == token
            }))
    }

    pub fn release(&self, window: &str, token: u64) -> Result<(), String> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if registry
            .session
            .as_ref()
            .is_some_and(|owner| owner.window == window && owner.token == token)
        {
            registry.session = None;
        }
        let pending = if registry.session.is_none() {
            registry.pending_close.take()
        } else {
            None
        };
        drop(registry);
        self.publish();
        if let Some(label) = pending {
            self.close_confirmed(&label)?;
        }
        Ok(())
    }

    pub fn focus_session(&self) -> Result<(), String> {
        let app = &self.app;
        let label = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?
            .session
            .as_ref()
            .map(|owner| owner.window.clone())
            .ok_or("No active practice session")?;
        focus(app, &label)?;
        let id = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?
            .session
            .as_ref()
            .map(|owner| owner.id.clone())
            .ok_or("No active practice session")?;
        app.emit_to(label, "zipeek-session-focus", id)
            .map_err(|error| error.to_string())
    }

    pub fn request_close(&self, label: &str) -> Result<(), String> {
        let app = &self.app;
        let status = self.status(label)?;
        if status.closing {
            return Ok(());
        }
        if label == "main" && status.secondary_count > 0 {
            self.registry
                .lock()
                .map_err(|_| "Window registry unavailable")?
                .confirming_close = true;
            app.emit_to("main", "zipeek-confirm-close-all", status.secondary_count)
                .map_err(|error| error.to_string())?;
            focus(app, "main")
        } else {
            self.close_confirmed(label)
        }
    }

    pub fn close_confirmed(&self, label: &str) -> Result<(), String> {
        let app = &self.app;
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        if registry.maintenance.is_some() {
            return Err("Finish application maintenance before closing".into());
        }
        registry.confirming_close = false;
        if let Some(owner) = registry
            .session
            .as_ref()
            .filter(|owner| label == "main" || owner.window == label)
        {
            let id = owner.id.clone();
            let owner = owner.window.clone();
            registry.pending_close = Some(label.into());
            drop(registry);
            focus(app, &owner)?;
            return app
                .emit_to(owner, "zipeek-session-close", id)
                .map_err(|error| error.to_string());
        }
        if label == "main" {
            registry.closing = true;
        }
        drop(registry);
        self.publish();
        if label == "main" {
            crate::shutdown::request(app);
        } else if let Some(window) = app.get_webview_window(label) {
            window.destroy().map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    pub fn cancel_close(&self) {
        if let Ok(mut registry) = self.registry.lock() {
            registry.pending_close = None;
            registry.confirming_close = false;
        }
    }

    pub fn invalidate(&self, domain: &str) {
        if let Err(error) = self.app.emit("zipeek-data-changed", [domain]) {
            tracing::error!(event="data_invalidation_failed", %error);
        }
    }

    pub fn closed(&self, label: &str) {
        if let Ok(mut registry) = self.registry.lock() {
            registry.windows.remove(label);
            registry.audio_clients.remove(label);
            registry.audio_waiting.remove(label);
            registry.audio_notify.notify_waiters();
            if registry
                .session
                .as_ref()
                .is_some_and(|owner| owner.window == label)
            {
                registry.session = None;
            }
        }
        self.publish();
    }

    pub fn capture_geometry(&self, window: &WebviewWindow) -> Result<(), String> {
        let app = &self.app;
        if window.is_minimized().map_err(|error| error.to_string())? {
            return Ok(());
        }
        let maximized = window.is_maximized().map_err(|error| error.to_string())?;
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| "Window registry unavailable")?;
        let saved = registry
            .windows
            .get_mut(window.label())
            .ok_or("Unknown application window")?;
        if maximized {
            if let Some(saved) = saved {
                saved.maximized = true;
            }
        } else {
            let size = window
                .inner_size()
                .map_err(|error| error.to_string())?
                .to_logical::<u32>(window.scale_factor().map_err(|error| error.to_string())?);
            let position = window.outer_position().map_err(|error| error.to_string())?;
            *saved = Some(WindowGeometry {
                width: size.width,
                height: size.height,
                x: position.x,
                y: position.y,
                maximized,
            });
        }
        let geometry = saved.clone();
        let jobs = registry.geometry_jobs.clone();
        drop(registry);
        if window.label() == "main" && geometry.is_some() {
            let app = app.clone();
            let windows = self.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let result = (|| {
                    let _job = jobs
                        .lock()
                        .map_err(|_| "Geometry persistence unavailable")?;
                    let geometry = windows
                        .registry
                        .lock()
                        .map_err(|_| "Window registry unavailable")?
                        .windows
                        .get("main")
                        .cloned()
                        .flatten();
                    let Some(geometry) = geometry else {
                        return Ok::<(), String>(());
                    };
                    let preferences = app.state::<NativePreferences>();
                    let before = preferences.read()?.preferences;
                    let mut after = before.clone();
                    after.primary_geometry = Some(geometry);
                    let changes =
                        preference_changes(&before, &after).map_err(|error| error.to_string())?;
                    preferences
                        .update(&changes)
                        .and_then(|commit| match commit.error {
                            Some(error) => Err(error),
                            None => Ok(()),
                        })
                })();
                if let Err(error) = result {
                    tracing::error!(event="window_geometry_save_failed", %error);
                }
            });
        }
        Ok(())
    }
}

fn focus(app: &AppHandle, label: &str) -> Result<(), String> {
    let window = app
        .get_webview_window(label)
        .ok_or("Application window is no longer available")?;
    window
        .unminimize()
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus())
        .map_err(|error| error.to_string())
}

fn place(window: &WebviewWindow, x: i32, y: i32) -> Result<(), String> {
    let monitors = window
        .available_monitors()
        .map_err(|error| error.to_string())?;
    let monitor = monitors
        .iter()
        .find(|monitor| {
            let area = monitor.work_area();
            x >= area.position.x
                && y >= area.position.y
                && i64::from(x) < i64::from(area.position.x) + i64::from(area.size.width)
                && i64::from(y) < i64::from(area.position.y) + i64::from(area.size.height)
        })
        .or_else(|| monitors.first())
        .ok_or("No monitor is available")?;
    let area = monitor.work_area();
    let size = window.outer_size().map_err(|error| error.to_string())?;
    let max_x = i64::from(area.position.x) + i64::from(area.size.width.saturating_sub(size.width));
    let max_y =
        i64::from(area.position.y) + i64::from(area.size.height.saturating_sub(size.height));
    window
        .set_position(PhysicalPosition::new(
            i64::from(x).clamp(i64::from(area.position.x), max_x) as i32,
            i64::from(y).clamp(i64::from(area.position.y), max_y) as i32,
        ))
        .map_err(|error| error.to_string())
}

pub struct MaintenanceOperation {
    windows: ApplicationWindows,
    access: Option<tokio::sync::OwnedRwLockWriteGuard<()>>,
    complete: bool,
}

impl MaintenanceOperation {
    pub fn fail(mut self, error: &str) {
        if let Ok(mut registry) = self.windows.registry.lock() {
            registry.maintenance = Some(MaintenanceStatus {
                phase: MaintenancePhase::Recovery,
                description: error.into(),
            });
        }
        self.complete = true;
        self.access.take();
        self.windows.publish();
    }

    pub fn finish(mut self) {
        if let Ok(mut registry) = self.windows.registry.lock() {
            registry.maintenance = Some(MaintenanceStatus {
                phase: MaintenancePhase::Refreshing,
                description: "Refreshing application resources".into(),
            });
        }
        self.windows.publish();
        if let Err(error) = self.windows.app.emit(
            "zipeek-data-changed",
            ["learning", "word_sets", "dictionary"],
        ) {
            tracing::error!(event="data_invalidation_failed", %error);
        }
        self.complete = true;
        if let Ok(mut registry) = self.windows.registry.lock() {
            registry.maintenance = None;
        }
        self.access.take();
        self.windows.publish();
    }
}

impl Drop for MaintenanceOperation {
    fn drop(&mut self) {
        if !self.complete {
            if let Ok(mut registry) = self.windows.registry.lock() {
                registry.maintenance = Some(MaintenanceStatus {
                    phase: MaintenancePhase::Recovery,
                    description: "Application maintenance did not finish. Retry resource recovery."
                        .into(),
                });
            }
            self.windows.publish();
        }
    }
}

pub struct HistoryCleanupAccess {
    windows: ApplicationWindows,
    _access: tokio::sync::OwnedRwLockReadGuard<()>,
}

impl Drop for HistoryCleanupAccess {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.windows.registry.lock() {
            registry.history_cleanup = false;
        }
    }
}
