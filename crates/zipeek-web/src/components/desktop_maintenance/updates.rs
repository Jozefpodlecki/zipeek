use std::collections::HashMap;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::{use_navigator, use_route};
use zipeek_services::maintenance::{MaintenanceAction, UpdatePhase};

use crate::{hooks::use_app_environment, route::Route};

use super::{BUTTON, bytes, use_maintenance};

#[function_component(UpdateNotice)]
pub(crate) fn update_notice() -> Html {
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

#[function_component(AppUpdateSettings)]
pub(crate) fn app_update_settings() -> Html {
    let environment = use_app_environment();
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
    if !environment.is_desktop {
        return Html::default();
    }
    let state = &maintenance.state;
    let busy = state.pending.is_some() || state.update.as_ref().is_some_and(|u| u.phase.busy());
    html! {
        <section class="space-y-4 rounded-2xl border border-line bg-surface p-5 sm:p-6" aria-labelledby="app-updates-heading" data-app-updates="">
            <h2 id="app-updates-heading" class="text-xl font-semibold">{"App updates"}</h2>
            <p class="text-sm text-muted">{"Zipeek checks for a new version at startup. Downloads and installation start only when you choose."}</p>
            if let Some(update) = &state.update {
                <p class="text-sm">{format!("Installed version: {}", update.current)}</p>
                <p role="status" aria-live="polite" data-update-phase={format!("{:?}", update.phase).to_lowercase()}>{match update.phase {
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
                    UpdatePhase::Failed => "The update could not be completed.",
                }}</p>
                if let Some(version) = &update.version {
                    <p class="font-medium">{format!("Available version: {version}")}</p>
                }
                if let Some(notes) = &update.notes {
                    <p class="max-h-48 overflow-y-auto whitespace-pre-wrap text-sm text-muted">{notes}</p>
                }
                if matches!(update.phase, UpdatePhase::Downloading | UpdatePhase::Verifying) {
                    if let Some(total) = update.total.filter(|total| *total > 0) {
                        <progress class="h-2 w-full accent-accent" max={total.to_string()} value={update.received.min(total).to_string()} aria-label="App update download progress" />
                        <p class="text-sm text-muted">{format!("{} of {}", bytes(update.received), bytes(total))}</p>
                    } else {
                        <progress class="h-2 w-full accent-accent" aria-label="App update download progress" />
                        <p class="text-sm text-muted">{bytes(update.received)}</p>
                    }
                }
                if let Some(error) = &update.error { <p role="alert" class="text-sm text-red-600 dark:text-red-400">{error}</p> }
                <div class="flex flex-wrap gap-2">
                    <button type="button" class={BUTTON} data-update-check="" onclick={on_check} disabled={busy || update.phase == UpdatePhase::Unconfigured}>{"Check for updates"}</button>
                    if update.version.is_some() && matches!(update.phase, UpdatePhase::Available | UpdatePhase::Failed) {
                        <button type="button" class={BUTTON} data-update-download="" onclick={on_download} disabled={busy}>{if update.phase == UpdatePhase::Failed {"Retry download"} else {"Download update"}}</button>
                    }
                    if update.phase == UpdatePhase::Ready || update.phase == UpdatePhase::Failed && update.ready {
                        <button type="button" class={BUTTON} data-update-install="" onclick={on_install} disabled={busy}>{if update.phase == UpdatePhase::Failed {"Retry installation"} else {"Install & restart"}}</button>
                    }
                </div>
                if update.phase == UpdatePhase::Ready {
                    <p class="text-sm text-muted">{"Finish your activity and save results before installing. Zipeek will stop its local services and restart. Saved unfinished practice is kept."}</p>
                }
            } else {
                <p role="status">{"Loading update status..."}</p>
                <button type="button" class={BUTTON} onclick={on_check} disabled={busy}>{"Retry"}</button>
            }
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <p role="alert" class="text-sm text-red-600 dark:text-red-400">{error}</p>
            }
        </section>
    }
}
