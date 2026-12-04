use crate::platform::browser::use_browser_navigator;
use std::{cell::RefCell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use web_sys::Clipboard;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::copy_hanzi;
use zipeek_exercises::ai_narrative::NarrativeSettings;

use crate::practice::generated::GenerationFailure;

const ACTION_CLASSES: &str = "flex size-9 shrink-0 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-50";

#[derive(Properties, PartialEq)]
pub struct GenerationErrorProps {
    pub failure: GenerationFailure,
    pub exercise_id: String,
    pub session_id: String,
    pub position: String,
    pub attempt: u32,
    pub settings: Option<NarrativeSettings>,
    pub on_retry: Callback<MouseEvent>,
}

fn copy_action(
    clipboard: Clipboard,
    text: String,
    status: UseStateHandle<Option<&'static str>>,
    mounted: Rc<RefCell<bool>>,
) -> Callback<MouseEvent> {
    Callback::from(move |_: MouseEvent| {
        let clipboard = clipboard.clone();
        let text = text.clone();
        let status = status.clone();
        let mounted = mounted.clone();
        spawn_local(async move {
            let result = copy_hanzi(&clipboard, &text).await;
            if *mounted.borrow() {
                status.set(Some(if result.is_ok() {
                    "Copied to clipboard"
                } else {
                    "Could not copy to clipboard"
                }));
            }
        });
    })
}

#[function_component(GenerationErrorView)]
pub fn generation_error_view(props: &GenerationErrorProps) -> Html {
    let clipboard = use_browser_navigator().clipboard();
    let inspector_open = use_state(|| false);
    let formatted = use_state(|| false);
    let status = use_state(|| None::<&'static str>);
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || *mounted.borrow_mut() = false
        });
    }
    let failure = &props.failure;
    let parsed = failure
        .response
        .as_deref()
        .filter(|_| !failure.response_truncated)
        .and_then(|response| serde_json::from_str::<serde_json::Value>(response).ok());
    let pretty = parsed
        .as_ref()
        .and_then(|value| serde_json::to_string_pretty(value).ok());
    let mut rows = vec![
        ("Exercise", props.exercise_id.clone()),
        ("Session step", props.position.clone()),
        ("Attempt", props.attempt.to_string()),
        ("Failure stage", failure.stage.label().to_owned()),
        ("Session ID", props.session_id.clone()),
    ];
    if let Some(model) = &failure.model {
        rows.push(("Model", model.clone()));
    }
    if let Some(elapsed) = failure.elapsed_ms {
        rows.push(("Elapsed", format!("{:.2} s", elapsed as f64 / 1000.0)));
    }
    if let Some(settings) = props.settings {
        if props.exercise_id == "conversation-practice" {
            let actual = parsed
                .as_ref()
                .and_then(|value| value.get("turns"))
                .and_then(serde_json::Value::as_array)
                .map(|turns| turns.len());
            rows.push(("Requested turns", settings.dialogue_turns.to_string()));
            if let Some(actual) = actual {
                rows.push(("Generated turns", actual.to_string()));
            }
        } else {
            rows.push((
                "Requested sentences",
                settings.passage_sentences.to_string(),
            ));
            let actual = parsed
                .as_ref()
                .and_then(|value| value.get("sentences"))
                .and_then(serde_json::Value::as_array)
                .map(|sentences| sentences.len());
            if let Some(actual) = actual {
                rows.push(("Generated sentences", actual.to_string()));
            }
            if props.exercise_id == "story-builder" {
                rows.push(("Requested gaps", settings.story_gaps.to_string()));
            }
        }
    }
    let mut diagnostics = format!("Exercise generation failed\n{}\n", failure.message);
    for (label, value) in &rows {
        diagnostics.push_str(&format!("{label}: {value}\n"));
    }
    let on_copy_diagnostics = copy_action(
        clipboard.clone(),
        diagnostics,
        status.clone(),
        mounted.clone(),
    );
    let on_copy_response = copy_action(
        clipboard,
        failure.response.clone().unwrap_or_default(),
        status.clone(),
        mounted,
    );
    let toggle_inspector = {
        let inspector_open = inspector_open.clone();
        Callback::from(move |_: MouseEvent| inspector_open.set(!*inspector_open))
    };
    let toggle_format = {
        let formatted = formatted.clone();
        Callback::from(move |_: MouseEvent| formatted.set(!*formatted))
    };
    let shown_response = if *formatted {
        pretty.as_deref().or(failure.response.as_deref())
    } else {
        failure.response.as_deref()
    };
    html! {
        <section class="w-full space-y-4" data-component="practice-generation-error" data-state="failed" data-practice-generation-error="">
            <div class="flex items-center gap-3">
                <span class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-raised text-accent" aria-hidden="true"><Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="20px" height="20px" /></span>
                <div class="min-w-0 flex-1">
                    <h2 class="text-lg font-semibold text-ink">{"Exercise generation failed"}</h2>
                    <p class="text-xs text-muted">{"No score was recorded."}</p>
                </div>
            </div>
            <p role="alert" class="break-words rounded-lg border border-line bg-raised p-3 text-sm text-ink">{&failure.message}</p>
            <section class="rounded-xl border border-line bg-surface p-3" data-practice-error-diagnostics="">
                <h3 class="mb-2 text-sm font-medium text-ink">{"Diagnostics"}</h3>
                <dl class="grid grid-cols-[minmax(6rem,auto)_minmax(0,1fr)] gap-x-4 gap-y-2 text-xs">
                    {for rows.iter().map(|(label, value)| html! {
                        <><dt class="text-muted">{*label}</dt><dd class="break-all text-ink">{value}</dd></>
                    })}
                </dl>
            </section>
            if *inspector_open {
                <section class="space-y-2 rounded-xl border border-line bg-raised p-3" data-practice-generation-response="">
                    <div class="flex items-center justify-between gap-2">
                        <h3 class="text-sm font-medium text-ink">{if *formatted { "Parsed JSON" } else { "Model response" }}</h3>
                        <div class="flex gap-1">
                            if pretty.is_some() {
                                <button type="button" class={ACTION_CLASSES} title={if *formatted { "Show original response" } else { "Show formatted JSON" }} aria-label={if *formatted { "Show original response" } else { "Show formatted JSON" }} aria-pressed={(*formatted).to_string()} onclick={toggle_format}><Icon data={IconData::LUCIDE_CODE} width="16px" height="16px" /></button>
                            }
                            <button type="button" class={ACTION_CLASSES} title="Copy original response" aria-label="Copy original response" onclick={on_copy_response} disabled={failure.response.as_ref().is_none_or(|response| response.trim().is_empty())}><Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" /></button>
                        </div>
                    </div>
                    if failure.response_truncated { <p class="text-xs text-muted">{"Response truncated to the diagnostic size limit."}</p> }
                    if let Some(response) = shown_response {
                        <pre class="max-h-64 overflow-auto whitespace-pre-wrap break-all rounded-md bg-surface p-3 text-xs text-ink" tabindex="0">{response}</pre>
                    } else { <p class="text-xs text-muted">{"No model response was returned."}</p> }
                </section>
            }
            <div class="flex flex-wrap items-center justify-end gap-2">
                if let Some(message) = *status { <span class="mr-auto text-xs text-muted" role="status">{message}</span> }
                <button type="button" class={ACTION_CLASSES} title="Inspect model response" aria-label="Inspect model response" aria-expanded={(*inspector_open).to_string()} onclick={toggle_inspector} disabled={failure.response.is_none()}><Icon data={IconData::LUCIDE_CODE} width="18px" height="18px" /></button>
                <button type="button" class={ACTION_CLASSES} title="Copy diagnostics" aria-label="Copy diagnostics" onclick={on_copy_diagnostics}><Icon data={IconData::LUCIDE_COPY} width="18px" height="18px" /></button>
                <button type="button" data-action="retry-practice-generation" class="flex size-9 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" onclick={props.on_retry.clone()} title="Retry generation" aria-label="Retry generation"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px" /></button>
            </div>
        </section>
    }
}
