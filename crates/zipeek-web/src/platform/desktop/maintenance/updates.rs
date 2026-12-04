use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::use_is_desktop;
use std::collections::HashMap;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::{use_navigator, use_route};
use zipeek_services::maintenance::{
    MaintenanceAction, UpdateFailureKind, UpdateFailureStage, UpdatePhase,
};
use zipeek_ui::status::{StatusKind, StatusNotice};

use crate::app::Route;
use crate::shared::notifications::use_notification_service;
use wasm_bindgen_futures::spawn_local;

use super::{BUTTON, bytes, progress::TransferProgress, use_maintenance};

#[function_component(UpdateNotice)]
pub fn update_notice() -> Html {
    let maintenance = use_maintenance();
    let navigator = use_navigator();
    let route = use_route::<Route>();
    let on_review = Callback::from(move |_| {
        if let Some(navigator) = &navigator
            && let Err(error) = navigator
                .push_with_query(&Route::Settings, &HashMap::from([("section", "updates")]))
        {
            log::warn!("Could not open update settings: {error}");
        }
    });
    let Some(update) = &maintenance.state.update else {
        return Html::default();
    };
    if route == Some(Route::Settings)
        || update.version.is_none()
        || !matches!(
            update.phase,
            UpdatePhase::Available
                | UpdatePhase::Downloading
                | UpdatePhase::Verifying
                | UpdatePhase::Ready
                | UpdatePhase::Failed
        )
        || maintenance.state.hidden_version == update.version
    {
        return Html::default();
    }
    html! {
        <aside class="fixed bottom-4 right-4 z-[90] max-w-[calc(100vw-2rem)] rounded-2xl border border-accent/50 bg-canvas p-4 text-ink shadow-lg sm:w-96" aria-label="App update available" data-app-update-notice="">
            <div class="flex items-start gap-3">
                <Icon data={IconData::LUCIDE_DOWNLOAD} width="20px" height="20px" />
                <div class="min-w-0 flex-1 space-y-2">
                    <p class="font-semibold">{format!("Zipeek {} is available", update.version.as_deref().unwrap_or_default())}</p>
                    <p class="text-sm text-muted">{format!("Installed version: {}", update.current)}</p>
                    if let Some(notes) = &update.notes {
                        <p class="line-clamp-2 text-sm text-muted">{notes.chars().take(240).collect::<String>()}</p>
                    }
                    <p class="text-sm text-muted" role="status">{
                        match update.phase {
                            UpdatePhase::Downloading => format!("Downloaded {}", bytes(update.received)),
                            UpdatePhase::Verifying => "Verifying the download".to_owned(),
                            UpdatePhase::Ready => "Verified and ready to install".to_owned(),
                            UpdatePhase::Failed => "Update needs attention. Open Settings to retry.".to_owned(),
                            _ => "Download and install when you are ready.".to_owned(),
                        }
                    }</p>
                    <div class="flex flex-wrap gap-2">
                        <button type="button" class={BUTTON} onclick={on_review}>{"Download & install"}</button>
                        <button type="button" class={BUTTON} onclick={maintenance.later}>{"Later"}</button>
                    </div>
                </div>
            </div>
        </aside>
    }
}

fn failure_summary(
    stage: Option<UpdateFailureStage>,
    kind: Option<UpdateFailureKind>,
    http_status: Option<u16>,
) -> (&'static str, &'static str) {
    use UpdateFailureKind as Kind;
    match kind {
        Some(Kind::Configuration) => {
            return (
                "Update configuration invalid",
                "The configured release endpoint is not usable.",
            );
        }
        Some(Kind::Connection) => {
            return (
                "Update server unreachable",
                "The connection could not be established. Check connectivity and retry.",
            );
        }
        Some(Kind::Timeout) => {
            return (
                "Update server timed out",
                "The server did not respond before the deadline.",
            );
        }
        Some(Kind::HttpResponse) if http_status == Some(404) => {
            return (
                "Release information not found",
                "The server returned HTTP 404.",
            );
        }
        Some(Kind::HttpResponse) => {
            return (
                "Update server returned an error",
                "The request failed with an HTTP error. See the status in diagnostics.",
            );
        }
        Some(Kind::Authentication) => {
            return (
                "Update access denied",
                "The server rejected authentication or access.",
            );
        }
        Some(Kind::InvalidMetadata) => {
            return (
                "Invalid release metadata",
                "The release information is malformed or unsupported.",
            );
        }
        Some(Kind::UnsupportedPlatform) => {
            return (
                "No compatible update",
                "The release does not support this platform or architecture.",
            );
        }
        Some(Kind::Signature) => {
            return (
                "Update verification failed",
                "The installer signature or signed version could not be verified. Installation is blocked.",
            );
        }
        _ => {}
    }
    match stage {
        Some(UpdateFailureStage::Manifest) => (
            "Unable to check for updates",
            "The update server did not provide usable release information. The connection, HTTP response or release manifest may be at fault.",
        ),
        Some(UpdateFailureStage::Download) => (
            "Update download interrupted",
            "Retry the download. The installed application has not changed.",
        ),
        Some(UpdateFailureStage::Verification) => (
            "Update verification failed",
            "The downloaded installer could not be verified. Installation is blocked.",
        ),
        Some(UpdateFailureStage::Preparation) => (
            "Unable to prepare installation",
            "The application could not complete the required shutdown or data-saving steps.",
        ),
        Some(UpdateFailureStage::Installation) => (
            "Unable to install update",
            "The installer did not complete successfully.",
        ),
        _ => (
            "Update operation failed",
            "Review the diagnostic details and retry the operation.",
        ),
    }
}

#[function_component(AppUpdateSettings)]
pub fn app_update_settings() -> Html {
    let cap_is_desktop = use_is_desktop();
    let cap_navigator = use_browser_navigator();
    let maintenance = use_maintenance();
    let on_check = {
        let act = maintenance.act.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::Check))
    };
    let on_download = {
        let act = maintenance.act.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::DownloadUpdate))
    };
    let on_install = {
        let act = maintenance.act.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::InstallUpdate))
    };
    let notifications = use_notification_service();
    if !cap_is_desktop {
        return Html::default();
    }
    let state = &maintenance.state;
    let diagnostics = state.update.as_ref().and_then(|update| update.error.as_ref().map(|error| format!("Installed: {}\nServer: {}\nStage: {:?}\nCause: {:?}\nHTTP status: {:?}\nDetails: {}", update.current, update.server_origin.as_deref().unwrap_or("Unavailable"), update.failure_stage, update.failure_kind, update.http_status, error))).or_else(|| state.poll_error.clone()).or_else(|| state.action_error.clone());
    let on_copy = {
        let clipboard = cap_navigator.clipboard();
        let diagnostics = diagnostics.clone();
        Callback::from(move |_| {
            let Some(value) = diagnostics.clone() else {
                return;
            };
            let clipboard = clipboard.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                match zipeek_browser::clipboard::copy_hanzi(&clipboard, &value).await {
                    Ok(_) => {
                        notifications.success("Diagnostics copied");
                    }
                    Err(_) => {
                        notifications.error("Could not copy diagnostics");
                    }
                }
            });
        })
    };
    let busy = state.pending.is_some() || state.update.as_ref().is_some_and(|u| u.phase.busy());
    html! {
        <section class="space-y-4 rounded-2xl border border-line bg-surface p-5 sm:p-6" aria-labelledby="app-updates-heading" data-app-updates="">
            <div class="flex items-center justify-between gap-3">
                <h2 id="app-updates-heading" class="text-xl font-semibold">{"App updates"}</h2>
                <button type="button" class="grid size-9 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent" title="Check for updates" aria-label="Check for updates" data-update-check="" onclick={on_check.clone()} disabled={busy || state.update.as_ref().is_some_and(|update| update.phase == UpdatePhase::Unconfigured)}><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px"/></button>
            </div>
            if let Some(update) = &state.update {
                <div class="grid gap-3 sm:grid-cols-2"><div class="rounded-lg border border-line p-3"><p class="text-xs text-muted">{"Installed version"}</p><p class="text-lg font-semibold tabular-nums">{&update.current}</p></div>
                if let Some(version) = &update.version { <div class="rounded-lg border border-line p-3"><p class="text-xs text-muted">{"Available version"}</p><p class="text-lg font-semibold tabular-nums">{version}</p></div> }</div>
                <div class="space-y-3 rounded-xl border border-line bg-raised p-4">
                <div class="flex items-center gap-2"><Icon data={if update.phase == UpdatePhase::Failed { IconData::LUCIDE_ALERT_TRIANGLE } else if update.phase == UpdatePhase::Current { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_INFO }} width="20px" height="20px"/>
                <p class="font-semibold" role="status" aria-live="polite" data-update-phase={format!("{:?}", update.phase).to_lowercase()}>{match update.phase {
                    UpdatePhase::Unconfigured => "Updates are not available for this build.",
                    UpdatePhase::Idle => "Ready to check for updates.",
                    UpdatePhase::Checking => "Checking for updates...",
                    UpdatePhase::Current => "You have the latest version.",
                    UpdatePhase::Available => "A new version is available.",
                    UpdatePhase::Downloading => "Downloading the update...",
                    UpdatePhase::Verifying => "Verifying the update signature...",
                    UpdatePhase::Ready => "The update is verified and ready to install.",
                    UpdatePhase::Preparing => "Stopping local services before installation...",
                    UpdatePhase::Installing => "Installing the update...",
                    UpdatePhase::Failed => failure_summary(update.failure_stage, update.failure_kind, update.http_status).0,
                }}</p></div>
                if update.phase == UpdatePhase::Failed { <p class="text-sm text-muted">{failure_summary(update.failure_stage, update.failure_kind, update.http_status).1}</p> }
                if let Some(notes) = &update.notes {
                    <p class="max-h-48 overflow-y-auto whitespace-pre-wrap text-sm text-muted">{notes}</p>
                }
                if matches!(update.phase, UpdatePhase::Downloading | UpdatePhase::Verifying) {
                    <TransferProgress received={update.received} total={update.total} label={"App update download progress".to_owned()} verifying={update.phase == UpdatePhase::Verifying} />
                }
                if let Some(error) = &update.error { <div role="alert" class="space-y-1 border-t border-line pt-3"><div class="flex items-center justify-between gap-2"><p class="text-xs font-semibold">{"Technical details"}</p><button type="button" title="Copy diagnostics" aria-label="Copy diagnostics" onclick={on_copy.clone()} class="grid size-8 place-items-center rounded-md border border-line hover:bg-surface"><Icon data={IconData::LUCIDE_COPY} width="16px"/></button></div><p class="break-words text-xs text-muted">{error}</p> if let Some(server) = &update.server_origin { <p class="break-all text-xs text-muted">{format!("Server: {server}")}</p> } if let Some(code) = update.http_status { <p class="text-xs text-muted">{format!("HTTP status: {code}")}</p> }</div> }
                <div class="flex flex-wrap gap-2">
                    if update.version.is_some() && (update.phase == UpdatePhase::Available || update.phase == UpdatePhase::Failed && !update.ready && matches!(update.failure_stage, Some(UpdateFailureStage::Download | UpdateFailureStage::Verification))) {
                        <button type="button" class={BUTTON} data-update-download="" onclick={on_download} disabled={busy}>{if update.phase == UpdatePhase::Failed {"Retry download"} else {"Download update"}}</button>
                    }
                    if update.phase == UpdatePhase::Ready || update.phase == UpdatePhase::Failed && update.ready {
                        <button type="button" class={BUTTON} data-update-install="" onclick={on_install} disabled={busy}>{if update.phase == UpdatePhase::Failed && matches!(update.failure_stage, Some(UpdateFailureStage::Preparation | UpdateFailureStage::Installation)) {"Retry installation"} else {"Install & restart"}}</button>
                    }
                </div>
                if update.phase == UpdatePhase::Ready {
                    <p class="text-sm text-muted">{"Finish your activity and save results before installing. Zipeek will stop its local services and restart. Saved unfinished practice is kept."}</p>
                }
                </div>
            } else {
                <p role="status">{"Loading update status..."}</p>
                <button type="button" class={BUTTON} onclick={on_check} disabled={busy}>{"Retry"}</button>
            }
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <StatusNotice kind={StatusKind::Error} message={error.clone()}/>
            }
        </section>
    }
}
