use yew::prelude::*;
use zipeek_services::maintenance::{DownloadPhase, MaintenanceAction, ModelSlot};

use crate::hooks::use_app_environment;

use super::{BUTTON, bytes, use_maintenance};

#[derive(Properties, PartialEq)]
pub(crate) struct ModelDownloadsProps {
    pub slots: Vec<ModelSlot>,
}

#[function_component(ModelDownloads)]
pub(crate) fn model_downloads(props: &ModelDownloadsProps) -> Html {
    let environment = use_app_environment();
    let maintenance = use_maintenance();
    if !environment.is_desktop {
        return Html::default();
    }
    let state = &maintenance.state;
    let global_busy = state.pending.is_some()
        || state
            .models
            .as_ref()
            .is_some_and(|m| m.packs.iter().any(|p| p.status.phase.busy()))
        || state.update.as_ref().is_some_and(|u| u.phase.busy());
    html! {
        <section class="space-y-4 rounded-2xl border border-line bg-surface p-5 sm:p-6" data-model-downloads="" aria-label="Local model downloads">
            <h2 class="text-lg font-semibold">{"Local models"}</h2>
            <p class="text-sm text-muted">{"Download only the models you need. Downloads come from Hugging Face and do not include your learning data. Selection takes effect the next time you start the service."}</p>
            {for props.slots.iter().copied().map(|slot| {
                let on_choose = { let act = maintenance.act.clone(); Callback::from(move |_| act.emit(MaintenanceAction::ChooseExisting(slot))) };
                html! {
                    <div class="space-y-3 border-t border-line pt-4" data-model-slot={format!("{:?}", slot).to_lowercase()}>
                        <h3 class="font-semibold">{slot.label()}</h3>
                        if let Some(models) = &state.models {
                            <p class="break-all text-sm text-muted">{format!("Selected: {}", models.selections.get(&slot).map(String::as_str).unwrap_or("Current service default"))}</p>
                            {for models.packs.iter().filter(|pack| pack.slot == slot).map(|pack| {
                                let on_download = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::DownloadModel(id.clone()))) };
                                let on_cancel = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::CancelModel(id.clone()))) };
                                let on_select = { let act = maintenance.act.clone(); let id = pack.id.clone(); Callback::from(move |_| act.emit(MaintenanceAction::SelectModel(id.clone()))) };
                                let status = &pack.status;
                                html! {
                                    <article key={pack.id.clone()} class="space-y-2 rounded-xl border border-line bg-raised p-4" data-model-pack={pack.id.clone()}>
                                        <p class="font-medium">{&pack.name}</p>
                                        <p class="text-sm text-muted">{format!("Download: {}. Allow additional free space for transfer and verification.", bytes(status.total))}</p>
                                        <p class="text-sm text-muted">{&pack.hardware}</p>
                                        <p class="flex flex-wrap gap-3 text-sm">
                                            <a href={pack.source.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">{"Model source"}</a>
                                            <a href={pack.license_url.clone()} target="_blank" rel="noopener noreferrer" class="text-accent underline">{format!("License: {}", pack.license)}</a>
                                        </p>
                                        <p role="status" aria-live="polite">{match status.phase {
                                            DownloadPhase::Missing => "Not downloaded",
                                            DownloadPhase::Downloading => "Downloading...",
                                            DownloadPhase::Verifying => "Verifying model files...",
                                            DownloadPhase::Installed if pack.selected => "Selected. Applied on the next service start.",
                                            DownloadPhase::Installed => "Downloaded. Select to verify and use this model.",
                                            DownloadPhase::Cancelled => "Download cancelled. Partial files are kept for resuming.",
                                            DownloadPhase::Failed => "Download needs attention.",
                                        }}</p>
                                        if status.phase.busy() {
                                            <progress class="h-2 w-full accent-accent" max={status.total.max(1).to_string()} value={status.received.min(status.total).to_string()} aria-label={format!("{} download progress", pack.name)} />
                                            <p class="text-sm text-muted">{format!("{} of {}", bytes(status.received), bytes(status.total))}</p>
                                            <button type="button" class={BUTTON} data-model-cancel={pack.id.clone()} onclick={on_cancel} disabled={state.pending.is_some()}>{"Cancel"}</button>
                                        } else if status.phase == DownloadPhase::Installed {
                                            <button type="button" class={BUTTON} data-model-select={pack.id.clone()} onclick={on_select} disabled={global_busy || pack.selected}>{if pack.selected {"Selected"} else {"Use this model"}}</button>
                                        } else {
                                            <button type="button" class={BUTTON} data-model-download={pack.id.clone()} onclick={on_download} disabled={global_busy}>{match status.phase { DownloadPhase::Cancelled => "Resume download", DownloadPhase::Failed => "Retry download", _ => "Download model" }}</button>
                                        }
                                        if let Some(error) = &status.error { <p role="alert" class="text-sm text-red-600 dark:text-red-400">{error}</p> }
                                    </article>
                                }
                            })}
                        } else {
                            <p role="status" class="text-sm text-muted">{"Loading model information..."}</p>
                        }
                        <button type="button" class={BUTTON} onclick={on_choose} disabled={global_busy}>{"Use existing model"}</button>
                    </div>
                }
            })}
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <p role="alert" class="text-sm text-red-600 dark:text-red-400">{error}</p>
            }
            if state.pending.is_some() { <p role="status" class="text-sm text-muted">{"Checking your selection..."}</p> }
        </section>
    }
}
