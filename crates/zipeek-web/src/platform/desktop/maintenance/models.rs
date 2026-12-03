use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::{use_is_desktop, use_native_maintenance};
use yew::prelude::*;
use zipeek_ui::status::{StatusKind, StatusNotice};
use wasm_bindgen_futures::spawn_local;
use crate::shared::notifications::NotificationService;
use yew_icons::{Icon, IconData};
use super::progress::TransferProgress;
use zipeek_services::maintenance::AiModelResolution;
use zipeek_services::maintenance::{DownloadPhase, MaintenanceAction, ModelSlot};


use super::{BUTTON, bytes, use_maintenance};

#[derive(Properties, PartialEq)]
pub(crate) struct ModelDownloadsProps {
    pub slots: Vec<ModelSlot>,
    #[prop_or_default]
    pub embedded: bool,
}

#[function_component(ModelDownloads)]
pub(crate) fn model_downloads(props: &ModelDownloadsProps) -> Html {
    let cap_is_desktop = use_is_desktop();
    let cap_native_maintenance = use_native_maintenance();
    let cap_navigator = use_browser_navigator();
    let maintenance = use_maintenance();
    let service = crate::platform::service_hooks::use_ai_service();
    let notifications = use_context::<NotificationService>();
    let reveal = {
        let native = cap_native_maintenance.clone();
        let notifications = notifications.clone();
        Callback::from(move |_: MouseEvent| {
            let native = native.clone(); let notifications = notifications.clone();
            spawn_local(async move {
                if let Err(error) = native.reveal_ai_model().await {
                    if let Some(notifications) = notifications { notifications.error(error.to_string()); }
                }
            });
        })
    };
    if !cap_is_desktop {
        return Html::default();
    }
    let state = &maintenance.state;
    let container = if props.embedded { "space-y-3 min-w-0" } else { "space-y-3 min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-6" };
    let slot_container = if props.embedded { "space-y-3" } else { "space-y-3 border-t border-line pt-4" };
    let global_busy = state.pending.is_some()
        || state
            .models
            .as_ref()
            .is_some_and(|m| m.packs.iter().any(|p| p.status.phase.busy()))
        || state.update.as_ref().is_some_and(|u| u.phase.busy());
    html! {
        <section class={container} data-model-downloads="" aria-label="Local model downloads">
            if !props.embedded { <h2 class="text-lg font-semibold">{"Local models"}</h2> }
            <p class="text-xs text-muted">{"Model selection applies on the next service start."}</p>
            {for props.slots.iter().copied().map(|slot| {
                let on_choose = { let act = maintenance.act.clone(); Callback::from(move |_| act.emit(MaintenanceAction::ChooseExisting(slot))) };
                html! {
                    <div class={slot_container} data-model-slot={format!("{:?}", slot).to_lowercase()}>
                        if !props.embedded || props.slots.len() > 1 { <h3 class="text-sm font-semibold">{slot.label()}</h3> }
                        if let Some(models) = &state.models {
                            if slot == ModelSlot::Ai {
                                <div class="rounded-lg border border-line bg-canvas p-3 text-sm" data-ai-resolved-model="">
                                    <p class="font-medium">{"Selected for next start"}</p>
                                    {match &models.ai_resolution {
                                        AiModelResolution::Detected { path, origin } => {
                                            let copy = {
                                                let clipboard = cap_navigator.clipboard();
                                                let path = path.clone();
                                                let notifications = notifications.clone();
                                                Callback::from(move |_: MouseEvent| {
                                                    let clipboard = clipboard.clone(); let path = path.clone(); let notifications = notifications.clone();
                                                    spawn_local(async move {
                                                        let result = zipeek_browser::clipboard::copy_hanzi(&clipboard, &path).await;
                                                        if let Some(notifications) = notifications {
                                                            match result { Ok(()) => notifications.success("Model path copied"), Err(_) => notifications.error("Could not copy model path") }
                                                        }
                                                    });
                                                })
                                            };
                                            html! { <>
                                                <p class="text-xs text-muted">{origin.label()}</p>
                                                <p class="break-all text-xs">{path}</p>
                                                <div class="mt-2 flex justify-end gap-1">
                                                    <button type="button" onclick={reveal.clone()} class={BUTTON} title="Show model in folder" aria-label="Show model in folder"><Icon data={IconData::LUCIDE_FOLDER_OPEN} width="16px" height="16px" /></button>
                                                    <button type="button" onclick={copy} class={BUTTON} title="Copy model path" aria-label="Copy model path"><Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" /></button>
                                                </div>
                                            </> }
                                        },
                                        AiModelResolution::Missing => html! { <p class="text-xs text-muted">{"No GGUF model configured"}</p> },
                                        AiModelResolution::Invalid { message } => html! { <p class="break-words text-xs text-muted" role="alert">{message}</p> },
                                    }}
                                    <div class="mt-2 border-t border-line pt-2">
                                        <p class="text-xs font-medium">{"Running model"}</p>
                                        {match service.status.as_ref() {
                                            Some(status) if status.healthy || status.running => html! { <p class="break-all text-xs text-muted">{status.model_path.as_deref().unwrap_or("Running process has not reported its model path")}</p> },
                                            Some(_) => html! { <p class="text-xs text-muted">{"Service is stopped"}</p> },
                                            None => html! { <p class="text-xs text-muted">{"Service status unavailable"}</p> },
                                        }}
                                    </div>
                                </div>
                            } else {
                                <p class="break-all text-sm text-muted">{format!("Selected: {}", models.selections.get(&slot).map(String::as_str).unwrap_or("Current service default"))}</p>
                            }
                            if slot == ModelSlot::Ai { <p class="text-sm font-medium">{"Managed downloads (optional)"}</p> }
                            {for models.packs.iter().filter(|pack| pack.slot == slot).map(|pack| {
                                let on_download = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::DownloadModel(id.clone()))) };
                                let on_cancel = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::CancelModel(id.clone()))) };
                                let on_select = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::SelectModel(id.clone()))) };
                                let status = &pack.status;
                                html! {
                                    <article key={pack.id.clone()} class="space-y-2 rounded-xl border border-line bg-raised p-3" data-model-pack={pack.id.clone()} data-model-selected={pack.selected.to_string()}>
                                        <p class="font-medium">{&pack.name}</p>
                                        <p class="text-xs text-muted">{format!("Download: {}", bytes(status.total))}</p>
                                        <p class="text-xs text-muted">{&pack.hardware}</p>
                                        <p class="flex flex-wrap gap-3 text-sm">
                                            <a href={pack.source.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">{"Model source"}</a>
                                            <a href={pack.license_url.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">{format!("License: {}", pack.license)}</a>
                                        </p>
                                        <p role="status" aria-live="polite" class="text-sm">{match status.phase {
                                            DownloadPhase::Missing => "Not downloaded",
                                            DownloadPhase::Downloading => "Downloading...",
                                            DownloadPhase::Verifying => "Verifying model files...",
                                            DownloadPhase::Installed if pack.selected => "Selected. Applied on the next service start.",
                                            DownloadPhase::Installed => "Downloaded. Select to verify and use this model.",
                                            DownloadPhase::Cancelled => "Download cancelled. Partial files are kept for resuming.",
                                            DownloadPhase::Failed => "Download needs attention.",
                                        }}</p>
                                        if status.phase.busy() {
                                            <TransferProgress received={status.received} total={Some(status.total)} label={format!("{} download progress", pack.name)} verifying={status.phase == DownloadPhase::Verifying} />
                                            <button type="button" class={BUTTON} data-model-cancel={pack.id.clone()} onclick={on_cancel} disabled={state.pending.is_some()} title="Cancel download" aria-label="Cancel download"><Icon data={IconData::LUCIDE_SQUARE} width="16px" height="16px" /></button>
                                        } else if status.phase == DownloadPhase::Installed {
                                            if !pack.selected {
                                                <button type="button" class={BUTTON} data-model-select={pack.id.clone()} onclick={on_select} disabled={global_busy} title="Select downloaded model" aria-label="Select downloaded model"><Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" /></button>
                                            }
                                        } else {
                                            <button type="button" class={BUTTON} data-model-download={pack.id.clone()} onclick={on_download} disabled={global_busy} title={match status.phase { DownloadPhase::Cancelled => "Resume download", DownloadPhase::Failed => "Retry download", _ => "Download model" }} aria-label={match status.phase { DownloadPhase::Cancelled => "Resume download", DownloadPhase::Failed => "Retry download", _ => "Download model" }}><Icon data={match status.phase { DownloadPhase::Cancelled => IconData::LUCIDE_PLAY, DownloadPhase::Failed => IconData::LUCIDE_REFRESH_CW, _ => IconData::LUCIDE_DOWNLOAD }} width="16px" height="16px" /></button>
                                        }
                                        if let Some(error) = &status.error { <StatusNotice kind={StatusKind::Error} message={error.clone()}/> }
                                    </article>
                                }
                            })}
                        } else {
                            <p role="status" class="text-sm text-muted">{"Loading model information..."}</p>
                        }
                        <button type="button" class={BUTTON} onclick={on_choose} disabled={global_busy} title="Browse local files" aria-label="Browse local files"><Icon data={IconData::LUCIDE_FOLDER} width="16px" height="16px" />{"Browse local files"}</button>
                    </div>
                }
            })}
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <StatusNotice kind={StatusKind::Error} message={error.clone()}/>
            }
            if state.pending.is_some() { <p role="status" class="text-sm text-muted">{"Checking your selection..."}</p> }
        </section>
    }
}
