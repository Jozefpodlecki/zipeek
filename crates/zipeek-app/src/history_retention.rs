use crate::windows::ApplicationWindows;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{App, Manager};
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_native::{database::NativeDatabase, preferences::NativePreferences};

pub fn initialize(app: &App) {
    let host = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(30)).await;
            let preferences_host = host.clone();
            let Ok(Ok(snapshot)) = tauri::async_runtime::spawn_blocking(move || {
                preferences_host.state::<NativePreferences>().read()
            })
            .await
            else {
                continue;
            };
            let policy = snapshot.preferences.history_retention;
            if !policy.enabled {
                continue;
            }
            let windows = host.state::<ApplicationWindows>();
            let Ok(Some(_access)) = windows.history_cleanup_access().await else {
                continue;
            };
            let Some(now_ms) = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|duration| i64::try_from(duration.as_millis()).ok())
            else {
                continue;
            };
            let request = HistoryPruneRequest {
                now_ms,
                minimum_age_ms: policy.minimum_age.milliseconds(),
                interval_ms: i64::from(policy.interval_minutes) * 60_000,
                batch_size: policy.batch_size,
            };
            match host.state::<NativeDatabase>().prune_history(request).await {
                Ok(removed) if removed > 0 => windows.invalidate("learning"),
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "History cleanup failed"),
            }
        }
    });
}
