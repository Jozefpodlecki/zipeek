use super::diagnostics::status;
use super::diagnostics::trace;
use crate::platform::service_hooks::use_is_desktop;

use super::{controller::use_ai_settings_controller, state::AiProvider};
use crate::platform::desktop::maintenance::ModelDownloads;
use zipeek_services::maintenance::ModelSlot;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AiSettingsTab {
    Provider,
    Models,
    Diagnostics,
}
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[function_component(AiTranslationSettings)]
pub fn ai_translation_settings() -> Html {
    let controller = use_ai_settings_controller();
    let tab = use_state(|| AiSettingsTab::Provider);
    let cap_is_desktop = use_is_desktop();
    let state = &controller.state;
    let local = state.provider() == AiProvider::Local && cap_is_desktop;
    let provider_card = "flex min-h-20 flex-col items-start gap-2 rounded-xl border p-4 text-left transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";
    let field = "min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-sm font-normal text-ink focus-visible:outline-2 focus-visible:outline-accent";
    let action = "inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line px-4 text-sm font-medium transition-colors hover:bg-raised disabled:cursor-theme-disabled disabled:opacity-50";
    let busy = state.test_busy() || state.model_discovery.is_some();
    let discovered_model = state.models.iter().any(|name| name == &state.model);

    html! {
        <section data-settings-ai="" class="rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-5">
            <div class="flex flex-wrap items-start justify-between gap-2">
                <div>
                    <h2 class="text-xl font-semibold">{"Language AI"}</h2>
                    <p class="mt-1 text-sm text-muted">{"Choose where language generation runs."}</p>
                </div>
            </div>
            <nav class="mt-4 flex flex-wrap gap-1 border-b border-line pb-2" aria-label="Language AI sections">
                {for [(AiSettingsTab::Provider, "Provider", IconData::LUCIDE_SERVER), (AiSettingsTab::Models, "Models", IconData::LUCIDE_FILE_BOX), (AiSettingsTab::Diagnostics, "Diagnostics", IconData::LUCIDE_INFO)].into_iter().filter(|(value, _, _)| *value != AiSettingsTab::Models || cap_is_desktop).map(|(value, label, icon)| {
                    let tab = tab.clone();
                    let active = *tab == value;
                    let onclick = Callback::from(move |_| tab.set(value));
                    html! { <button type="button" {onclick} data-ai-settings-subtab={match value { AiSettingsTab::Provider => "provider", AiSettingsTab::Models => "models", AiSettingsTab::Diagnostics => "diagnostics" }} aria-pressed={active.to_string()} class={classes!("inline-flex", "items-center", "gap-2", "rounded-lg", "px-3", "py-2", "text-sm", if active { "bg-accent-soft text-accent" } else { "text-muted hover:bg-raised" })}><Icon data={icon} width="16px" height="16px" />{label}</button> }
                })}
            </nav>
            if *tab == AiSettingsTab::Models {
                <div class="mt-3"><ModelDownloads slots={vec![ModelSlot::Ai]} embedded={true} /></div>
            }
            if *tab == AiSettingsTab::Provider {
            <div class="mt-4 grid gap-3 sm:grid-cols-2" role="group" aria-label="AI provider">
                if cap_is_desktop {
                    <button type="button" onclick={controller.on_local.clone()} data-ai-provider="local"
                        aria-pressed={local.to_string()}
                        class={classes!(provider_card, if local {"border-brand-action bg-brand-action/10 text-ink"} else {"border-line bg-raised/50 text-ink hover:border-brand-action/50 hover:bg-raised"})}>
                        <Icon data={IconData::LUCIDE_CPU} width="20px" height="20px" />
                        <span class="font-semibold">{"Zipeek Local AI"}</span>
                        <span class="text-xs font-normal text-muted">{"GGUF inference on this device"}</span>
                    </button>
                }
                <button type="button" onclick={controller.on_lmstudio.clone()} data-ai-provider="lmstudio"
                    aria-pressed={(!local).to_string()}
                    class={classes!(provider_card, if !local {"border-brand-action bg-brand-action/10 text-ink"} else {"border-line bg-raised/50 text-ink hover:border-brand-action/50 hover:bg-raised"})}>
                    <Icon data={IconData::LUCIDE_SERVER} width="20px" height="20px" />
                    <span class="font-semibold">{"LM Studio / OpenAI API"}</span>
                    <span class="text-xs font-normal text-muted">{"Connect to a model server"}</span>
                </button>
            </div>
            <div class="mt-4 space-y-4">
                if local {
                    <div class="rounded-xl border border-line bg-raised/50 p-4">
                        <div class="flex items-center gap-3">
                            <Icon data={IconData::LUCIDE_FILE_BOX} width="20px" height="20px" />
                            <div>
                                <p class="text-sm font-semibold">{"Local GGUF model"}</p>
                                <p class="text-xs text-muted">{"models/ai or ZIPEEK_AI_MODEL_PATH"}</p>
                            </div>
                        </div>
                        <p class="mt-3 text-xs text-muted">{"Choose or discover a GGUF in Models. Start the local server in Services."}</p>
                        <div class="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line bg-surface px-3 py-2">
                            <div>
                                <p class="text-xs text-muted">{"Endpoint"}</p>
                                <p class="font-mono text-sm">{"http://127.0.0.1:1430/v1"}</p>
                            </div>
                            <span class="text-xs text-muted">{"local-gguf"}</span>
                        </div>
                    </div>
                } else {
                    <label class="flex flex-col gap-2 text-sm font-semibold">
                        {"Server URL"}
                        <input data-ai-base-url="" type="url" value={state.url.clone()}
                            oninput={controller.on_url.clone()} placeholder="http://127.0.0.1:1234/v1/"
                            class={field} />
                    </label>
                    <div class="space-y-2">
                        <div class="flex items-center justify-between gap-2">
                            <span class="text-sm font-semibold">{"Model"}</span>
                            <button type="button" onclick={controller.on_discover.clone()}
                                disabled={busy || state.url.trim().is_empty()}
                                aria-label="Discover available models"
                                class="inline-flex items-center gap-2 rounded-lg px-2 py-1 text-xs text-muted hover:bg-raised hover:text-ink disabled:opacity-50">
                                <Icon data={IconData::LUCIDE_REFRESH_CW} width="15px" height="15px"
                                    class={if state.model_discovery.is_some() {"animate-spin motion-reduce:animate-none"} else {""}} />
                                {if state.model_discovery.is_some() {"Discovering"} else {"Discover models"}}
                            </button>
                        </div>
                        if !state.models.is_empty() {
                            <select value={if discovered_model {state.model.clone()} else {String::new()}}
                                onchange={controller.on_model_selected.clone()} aria-label="Available models" class={field}>
                                <option value="">{"Select a model"}</option>
                                {for state.models.iter().map(|name| html! {<option value={name.clone()}>{name}</option>})}
                            </select>
                            <details class="text-sm">
                                <summary class="cursor-theme-pointer text-xs text-muted hover:text-ink">{"Enter a model ID manually"}</summary>
                                <input data-ai-model-setting="" value={state.model.clone()}
                                    oninput={controller.on_model.clone()} aria-label="Manual model ID"
                                    placeholder="Model ID" class={classes!(field, "mt-2")} />
                            </details>
                        } else {
                            <input data-ai-model-setting="" value={state.model.clone()}
                                oninput={controller.on_model.clone()} aria-label="Model ID"
                                placeholder="Choose a model or enter its ID" class={field} />
                        }
                        if let Some(message) = &state.discovery_error {
                            <p role="alert" class="flex items-start gap-2 text-xs text-muted">
                                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="15px" height="15px" />
                                <span>{message}</span>
                            </p>
                        }
                    </div>
                    <details class="rounded-lg border border-line px-3 py-2">
                        <summary class="cursor-theme-pointer text-sm font-medium">{"Authentication (optional)"}</summary>
                        <div class="mt-3 space-y-2">
                            <label class="flex flex-col gap-2 text-xs font-semibold">
                                {"API key"}
                                <input data-ai-api-key="" type="password" autocomplete="off"
                                    value={state.key.clone()} oninput={controller.on_key.clone()}
                                    placeholder={if state.has_key {"Key already set"} else {"Leave blank if not required"}}
                                    class={field} />
                            </label>
                            if state.has_key {
                                <button type="button" onclick={controller.on_clear_key.clone()}
                                    class="text-xs text-muted underline-offset-2 hover:text-ink hover:underline">{"Clear saved key"}</button>
                            }
                            <p class="text-xs text-muted">{"Keys stay in this browser tab. LAN HTTP requests are unencrypted, and browser access requires an allowed origin."}</p>
                        </div>
                    </details>
                }
            </div>
            <div class="mt-4 flex justify-end">
                <button type="button" onclick={controller.on_save.clone()} data-ai-save="" disabled={busy || state.model.trim().is_empty()} title="Save provider" aria-label="Save provider" class={action}><Icon data={IconData::LUCIDE_SAVE} width="16px" height="16px" /></button>
            </div>
            {status(state)}
            }
            if *tab == AiSettingsTab::Diagnostics {
            <div class="mt-4 space-y-2 text-sm">
                <p class="break-all">{format!("Endpoint: {}", state.url)}</p>
                <p class="break-all">{format!("Requested model: {}", state.model)}</p>
                <p class="text-xs text-muted">{"Test the selected endpoint and model. A successful model listing does not establish successful inference."}</p>
            </div>
            <div class="mt-4 border-t border-line pt-4">
                <div class="flex flex-wrap items-center justify-end gap-2">
                    <button type="button" onclick={controller.on_test.clone()} data-ai-test-connection=""
                        disabled={busy || state.model.trim().is_empty()} class={action} title="Test inference" aria-label="Test inference">
                        if state.test_busy() {
                            <Icon data={IconData::LUCIDE_REFRESH_CW} width="16px" height="16px" class="animate-spin motion-reduce:animate-none" />

                        } else {
                            <Icon data={IconData::LUCIDE_PLUG} width="16px" height="16px" />

                        }
                    </button>
                    if state.test_busy() {
                        <button type="button" onclick={controller.on_cancel_test.clone()}
                            title="Dismiss connection test" aria-label="Dismiss connection test" class="min-h-10 rounded-lg px-3 text-sm text-muted hover:bg-raised hover:text-ink">
                            <Icon data={IconData::LUCIDE_X} width="16px" height="16px" />
                        </button>
                    }

                </div>
                {status(state)}
                {trace(state)}
            </div>
            }
        </section>
    }
}
