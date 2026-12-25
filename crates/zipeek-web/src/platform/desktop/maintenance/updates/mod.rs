use crate::platform::browser::use_clipboard;
use crate::platform::service_hooks::use_is_desktop;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::*;
use zipeek_ui::feedback::*;

use zipeek_plugin_web::contexts::notifications::use_notification_service;
use wasm_bindgen_futures::spawn_local;

use super::{BUTTON, progress::TransferProgress, use_maintenance};

mod failure;
mod notice;

use failure::failure_summary;
pub use notice::UpdateNotice;

#[function_component(AppUpdateSettings)]
pub fn app_update_settings() -> Html {
    let cap_is_desktop = use_is_desktop();
    let clipboard_handle = use_clipboard();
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
        let clipboard = clipboard_handle.clone();
        let diagnostics = diagnostics.clone();
        Callback::from(move |_| {
            let Some(value) = diagnostics.clone() else {
                return;
            };
            let clipboard = clipboard.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                match clipboard.write_nonempty_text(&value).await {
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
        <section
            class="space-y-4 rounded-2xl border border-line bg-surface p-5 sm:p-6"
            aria-labelledby="app-updates-heading"
            data-app-updates=""
        >
            <div class="flex items-center justify-between gap-3">
                <h2
                    id="app-updates-heading"
                    class={Typography::Subheading.class()}
                >{"App updates"}</h2>
                <IconButton
                    class="grid size-9 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                    title="Check for updates"
                    label="Check for updates"
                    on_click={on_check.clone()}
                    disabled={busy || state.update.as_ref().is_some_and(|update| update.phase == UpdatePhase::Unconfigured)}
                    data={DataAttributes::default().with("data-update-check", "")}
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18px"
                    height="18px"
                />
            </div>
            if let Some(update) = &state.update {
                <div class={GridStyle::TwoColumns.class()}><div class="rounded-lg border border-line p-3"><p class={Typography::Caption.class()}>{"Installed version"}</p><p class={Typography::SmallMetric.class()}>{&update.current}</p></div>
                if let Some(version) = &update.version { <div class="rounded-lg border border-line p-3"><p class={Typography::Caption.class()}>{"Available version"}</p><p class={Typography::SmallMetric.class()}>{version}</p></div> }</div>
                <div class="space-y-3 rounded-xl border border-line bg-raised p-4">
                <div class="flex items-center gap-2"><Icon data={if update.phase == UpdatePhase::Failed { IconData::LUCIDE_ALERT_TRIANGLE } else if update.phase == UpdatePhase::Current { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_INFO }} width="20px" height="20px"/>
                <p
                    class={Typography::Heading.class()}
                    role="status"
                    aria-live="polite"
                    data-update-phase={format!("{:?}", update.phase).to_lowercase()}
                >{match update.phase {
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
                if update.phase == UpdatePhase::Failed { <p class={Typography::BodyMuted.class()}>{failure_summary(update.failure_stage, update.failure_kind, update.http_status).1}</p> }
                if let Some(notes) = &update.notes {
                    <p class="max-h-48 overflow-y-auto whitespace-pre-wrap text-sm text-muted">{notes}</p>
                }
                if matches!(update.phase, UpdatePhase::Downloading | UpdatePhase::Verifying) {
                    <TransferProgress
                        received={update.received}
                        total={update.total}
                        label={"App update download progress".to_owned()}
                        verifying={update.phase == UpdatePhase::Verifying}
                    />
                }
                if let Some(error) = &update.error { <div role="alert" class="space-y-1 border-t border-line pt-3"><div class="flex items-center justify-between gap-2"><p class="text-xs font-semibold">{"Technical details"}</p><Button title="Copy diagnostics" label="Copy diagnostics" on_click={on_copy.clone()} class="grid size-8 place-items-center rounded-md border border-line hover:bg-surface"><Icon data={IconData::LUCIDE_COPY} width="16px"/></Button></div><p class="break-words text-xs text-muted">{error}</p> if let Some(server) = &update.server_origin { <p class="break-all text-xs text-muted">{format!("Server: {server}")}</p> } if let Some(code) = update.http_status { <p class={Typography::Caption.class()}>{format!("HTTP status: {code}")}</p> }</div> }
                <div class={FlowStyle::WrappingRow.class()}>
                    if update.version.is_some() && (update.phase == UpdatePhase::Available || update.phase == UpdatePhase::Failed && !update.ready && matches!(update.failure_stage, Some(UpdateFailureStage::Download | UpdateFailureStage::Verification))) {
                        <Button
                            class={BUTTON}
                            on_click={on_download}
                            disabled={busy}
                            data={DataAttributes::default().with("data-update-download", "")}
                        ><>{if update.phase == UpdatePhase::Failed {"Retry download"} else {"Download update"}}</></Button>
                    }
                    if update.phase == UpdatePhase::Ready || update.phase == UpdatePhase::Failed && update.ready {
                        <Button
                            class={BUTTON}
                            on_click={on_install}
                            disabled={busy}
                            data={DataAttributes::default().with("data-update-install", "")}
                        ><>{if update.phase == UpdatePhase::Failed && matches!(update.failure_stage, Some(UpdateFailureStage::Preparation | UpdateFailureStage::Installation)) {"Retry installation"} else {"Install & restart"}}</></Button>
                    }
                </div>
                if update.phase == UpdatePhase::Ready {
                    <p class={Typography::BodyMuted.class()}>{"Finish your activity and save results before installing. Zipeek will stop its local services and restart. Saved unfinished practice is kept."}</p>
                }
                </div>
            } else {
                <p role="status">{"Loading update status..."}</p>
                <Button
                    class={BUTTON}
                    on_click={on_check}
                    disabled={busy}
                >{"Retry"}</Button>
            }
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <StatusNotice
                    kind={StatusKind::Error}
                    message={error.clone()}
                />
            }
        </section>
    }
}
