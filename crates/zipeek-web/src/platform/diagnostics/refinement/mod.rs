mod history;
mod providers;

use std::{cell::Cell, rc::Rc};
use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_db::refinement::{HistoryRequest, RefinementHistory, RefinementStatus, WorkerConfig, WorkerPhase};
use zipeek_services::refinement::SourceStatus;
use crate::platform::{ai::use_ai_runtime, service_hooks::use_refinement_service};

const BUTTON: &str = "min-h-10 rounded-lg border border-line px-4 py-2 text-sm font-medium hover:bg-raised disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-accent";
const FIELD: &str = "min-h-10 rounded-lg border border-line bg-surface px-3 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent";

fn phase_label(phase: WorkerPhase) -> &'static str {
    match phase {
        WorkerPhase::Stopped => "Stopped",
        WorkerPhase::Starting => "Starting",
        WorkerPhase::Running => "Running",
        WorkerPhase::Stopping => "Stopping",
        WorkerPhase::Failed => "Failed",
    }
}

#[function_component(RefinementDiagnostics)]
pub fn refinement_diagnostics() -> Html {
    let service = use_refinement_service();
    let ai = use_ai_runtime();
    let config = ai.configuration();
    let snapshot = use_state(|| None::<RefinementStatus>);
    let sources = use_state(|| None::<SourceStatus>);
    let poll_error = use_state(|| None::<String>);
    let source_error = use_state(|| None::<String>);
    let action_message = use_state(|| None::<String>);
    let busy = use_state_eq(|| false);
    let index_busy = use_state_eq(|| false);
    let entry_id = use_state_eq(String::new);
    let context_tokens = use_state_eq(|| "20000".to_owned());
    let history_query = use_state_eq(String::new);
    let history_data = use_state(|| None::<RefinementHistory>);
    let history_busy = use_state_eq(|| false);
    let history_error = use_state(|| None::<String>);
    {
        let service = service.clone();
        let snapshot = snapshot.clone();
        let sources = sources.clone();
        let poll_error = poll_error.clone();
        let source_error = source_error.clone();
        use_effect_with((), move |_| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            spawn_local(async move {
                while !active.get() {
                    let result = service.status().await;
                    if active.get() { break; }
                    match result {
                        Ok(value) => { snapshot.set(Some(value)); poll_error.set(None); },
                        Err(error) => { poll_error.set(Some(error.to_string())); },
                    }
                    let result = service.sources().await;
                    if active.get() { break; }
                    match result {
                        Ok(value) => { sources.set(Some(value)); source_error.set(None); },
                        Err(error) => { source_error.set(Some(error.to_string())); },
                    }
                    TimeoutFuture::new(2500).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    let start = {
        let service = service.clone();
        let busy = busy.clone();
        let message = action_message.clone();
        let tokens = context_tokens.clone();
        let config = config.clone();
        let ai = ai.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy { return; }
            let Ok(context_tokens) = tokens.parse::<u32>() else { message.set(Some("Enter a valid context window".into())); return; };
            let request = WorkerConfig { endpoint: config.url.clone(), model: config.model.clone(), key: ai.key_for_endpoint(&config.url), context_tokens };
            let service = service.clone();
            let busy = busy.clone();
            let message = message.clone();
            busy.set(true);
            spawn_local(async move {
                message.set(Some(match service.start(request).await { Ok(_) => "Start requested".into(), Err(error) => error.to_string() }));
                busy.set(false);
            });
        })
    };
    let stop = {
        let service = service.clone(); let busy = busy.clone(); let message = action_message.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy { return; }
            let service = service.clone(); let busy = busy.clone(); let message = message.clone();
            busy.set(true);
            spawn_local(async move {
                message.set(Some(match service.stop().await { Ok(_) => "Stop requested; current claim will be settled".into(), Err(error) => error.to_string() }));
                busy.set(false);
            });
        })
    };
    let enqueue = {
        let service = service.clone(); let entry_id = entry_id.clone(); let message = action_message.clone(); let busy = busy.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy { return; }
            let Ok(id) = entry_id.trim().parse::<u32>() else { message.set(Some("Enter a positive lexical entry ID".into())); return; };
            if id == 0 { message.set(Some("Enter a positive lexical entry ID".into())); return; }
            let service = service.clone(); let busy = busy.clone(); let message = message.clone();
            busy.set(true);
            spawn_local(async move {
                message.set(Some(match service.enqueue(id).await { Ok(result) => format!("Prioritised {}", result.target), Err(error) => error.to_string() }));
                busy.set(false);
            });
        })
    };
    let prepare_index = {
        let service = service.clone(); let busy = index_busy.clone(); let message = action_message.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy { return; }
            let service = service.clone(); let busy = busy.clone(); let message = message.clone();
            busy.set(true);
            spawn_local(async move {
                message.set(Some(match service.prepare_kaikki().await { Ok(manifest) => format!("Kaikki ready: {} pointers", manifest.pointers), Err(error) => error.to_string() }));
                busy.set(false);
            });
        })
    };
    let search_history = {
        let service = service.clone(); let query = history_query.clone(); let data = history_data.clone(); let busy = history_busy.clone(); let error = history_error.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy { return; }
            let request = HistoryRequest { query: query.trim().into(), state: None, limit: 30 };
            let service = service.clone(); let data = data.clone(); let busy = busy.clone(); let error = error.clone();
            busy.set(true);
            spawn_local(async move {
                match service.history(request).await { Ok(value) => { data.set(Some(value)); error.set(None); }, Err(value) => error.set(Some(value.to_string())) }
                busy.set(false);
            });
        })
    };
    let status = (*snapshot).as_ref();
    let worker = status.map(|value| &value.worker);
    let phase = worker.map(|value| value.phase).unwrap_or_default();
    let active = matches!(phase, WorkerPhase::Running | WorkerPhase::Starting | WorkerPhase::Stopping);
    let queue = status.and_then(|value| value.queue.as_ref());
    let available = queue.is_some_and(|value| value.available);
    let source = (*sources).as_ref();
    let field_change = |value: UseStateHandle<String>| Callback::from(move |event: InputEvent| value.set(event.target_unchecked_into::<HtmlInputElement>().value()));
    html! {
        <section data-component="dictionary-refinement" class="space-y-5">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div><h3 class="font-semibold">{"Dictionary refinement"}</h3><p class="text-sm text-muted">{"Native development worker · explicit start · persistent operational dictionary"}</p></div>
                <div class="flex items-center gap-2">
                    <span data-refinement-phase={phase_label(phase)} class="text-sm font-semibold">{phase_label(phase)}</span>
                    <button type="button" class={BUTTON} onclick={start} disabled={*busy || active || !available || config.model.is_empty()} data-refinement-start="">{"Start"}</button>
                    <button type="button" class={BUTTON} onclick={stop} disabled={*busy || !active || phase == WorkerPhase::Stopping} data-refinement-stop="">{"Stop"}</button>
                </div>
            </div>
            {if let Some(error) = &*poll_error { html! { <p role="alert" class="text-sm text-muted">{error}</p> } } else { Html::default() }}
            {if let Some(error) = status.and_then(|value| value.queue_error.as_ref()) { html! { <p role="alert">{error}</p> } } else { Html::default() }}
            {if let Some(notice) = queue.and_then(|value| value.notice.as_ref()) { html! { <p role="status" class="rounded-lg border border-line p-3 text-sm">{notice}</p> } } else { Html::default() }}
            {if let Some(error) = worker.and_then(|value| value.error.as_ref()) { html! { <p role="alert" class="rounded-lg border border-line p-3 text-sm">{error}</p> } } else { Html::default() }}
            <section class="grid gap-3 rounded-xl border border-line p-4 sm:grid-cols-2">
                <div><p class="text-sm text-muted">{"AI endpoint"}</p><p class="break-all text-sm">{config.url.clone()}</p><p class="mt-2 text-sm text-muted">{"Model"}</p><p class="break-all text-sm">{if config.model.is_empty() { "Not configured".into() } else { config.model.clone() }}</p></div>
                <label class="flex flex-col gap-2 text-sm">{"Model context window (tokens)"}<input type="number" min="4096" max="131072" class={FIELD} value={(*context_tokens).clone()} oninput={field_change(context_tokens.clone())} disabled={active} /></label>
                <p class="text-xs text-muted sm:col-span-2">{"Uses the selected AI configuration. The worker is idle until started. External Baidu retrieval remains permission-controlled."}</p>
            </section>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                {for [("Completed this run", worker.map_or(0, |w| w.completed)), ("Deferred this run", worker.map_or(0, |w| w.deferred)), ("Failed attempts", worker.map_or(0, |w| w.failed)), ("AI tool calls", worker.map_or(0, |w| w.tool_calls))].into_iter().map(|(label, count)| html! { <div class="rounded-xl border border-line p-3"><p class="text-xs text-muted">{label}</p><p class="text-2xl font-semibold tabular-nums">{count}</p></div> })}
            </div>
            {if let Some(queue) = queue { html! { <section class="space-y-2 rounded-xl border border-line p-4"><h4 class="font-medium">{"Persistent queue"}</h4>{if !queue.initialized { html! { <p class="text-sm text-muted">{"Queue will be prepared when the worker starts or an entry is prioritised."}</p> } } else { html! { <div class="flex flex-wrap gap-3">{for queue.states.iter().map(|item| html! { <div class="rounded-lg bg-raised px-3 py-2"><p class="text-xs text-muted">{item.state.replace('_', " ")}</p><p class="font-semibold tabular-nums">{item.count}</p></div> })}</div> } }}{if let Some(totals) = &queue.totals { html! { <p class="text-sm text-muted">{format!("{} entries · {} raw records · {} eligible jobs · {} entries changed", totals.lexical_entries, totals.raw_records, totals.eligible_jobs, totals.refined_entries)}</p> } } else { Html::default() }}</section> } } else { Html::default() }}
            <section class="space-y-2 rounded-xl border border-line p-4"><h4 class="font-medium">{"Prioritise entry"}</h4><div class="flex flex-wrap gap-2"><input type="number" min="1" class={FIELD} placeholder="Lexical entry ID" aria-label="Lexical entry ID" value={(*entry_id).clone()} oninput={field_change(entry_id.clone())} /><button type="button" class={BUTTON} onclick={enqueue} disabled={*busy || !available}>{"Enqueue"}</button></div><p class="text-xs text-muted">{"Moves an eligible entry ahead of the normal queue. Authored entries are protected."}</p></section>
            <providers::ProviderPanel source={source.cloned()} error={(*source_error).clone()} prepare={prepare_index} busy={*index_busy} />
            {if let Some(message) = &*action_message { html! { <p role="status" class="rounded-lg border border-line p-3 text-sm">{message}</p> } } else { Html::default() }}
            <section class="space-y-3 rounded-xl border border-line p-4"><h4 class="font-medium">{"Live session"}</h4>{if let Some(worker) = worker { html! { <><p class="text-sm">{format!("{} · {} · {}", worker.target.as_deref().unwrap_or("No active target"), worker.headword.as_deref().unwrap_or("—"), worker.stage.as_deref().unwrap_or("idle"))}</p><div class="max-h-80 overflow-auto space-y-1 font-mono text-xs" data-refinement-events="">{for worker.events.iter().rev().map(|event| html! { <div class="grid grid-cols-[minmax(0,10rem)_1fr] gap-2 border-b border-line py-1"><span class="text-muted break-all">{&event.stage}</span><span class="whitespace-pre-wrap break-words">{&event.detail}</span></div> })}</div></> } } else { html! { <p class="text-sm text-muted">{"Waiting for worker status…"}</p> } }}</section>
            <section class="space-y-3 rounded-xl border border-line p-4"><h4 class="font-medium">{"Persisted history"}</h4><div class="flex flex-wrap gap-2"><input type="text" class={FIELD} placeholder="Headword or entry:ID" aria-label="History search" value={(*history_query).clone()} oninput={field_change(history_query.clone())}/><button type="button" class={BUTTON} onclick={search_history} disabled={*history_busy || !available}>{"Load history"}</button></div>{if let Some(error) = &*history_error { html! { <p role="alert">{error}</p> } } else { Html::default() }}{if let Some(data) = &*history_data { history::render(data) } else { Html::default() }}</section>
        </section>
    }
}
