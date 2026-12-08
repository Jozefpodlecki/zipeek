use super::{BUTTON, FIELD, field_change};
use crate::platform::service_hooks::use_refinement_service;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{HistoryRequest, RefinementHistory};

const PAGE_SIZE: u32 = 20;

#[derive(Clone, Default, PartialEq, Eq)]
struct Search {
    query: String,
    state: String,
    offset: u32,
    revision: u32,
}

#[function_component(HistoryPanel)]
pub fn history_panel() -> Html {
    let service = use_refinement_service();
    let query = use_state_eq(String::new);
    let filter = use_state_eq(String::new);
    let search = use_state_eq(Search::default);
    let data = use_state(|| None::<RefinementHistory>);
    let busy = use_state_eq(|| true);
    let error = use_state(|| None::<String>);
    {
        let data = data.clone();
        let busy = busy.clone();
        let error = error.clone();
        use_effect_with((*search).clone(), move |search| {
            let request = HistoryRequest {
                query: search.query.clone(),
                state: (!search.state.is_empty()).then(|| search.state.clone()),
                limit: PAGE_SIZE,
                offset: search.offset,
            };
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            busy.set(true);
            error.set(None);
            data.set(None);
            spawn_local(async move {
                let result = service.history(request).await;
                if active.get() {
                    return;
                }
                match result {
                    Ok(value) => data.set(Some(value)),
                    Err(value) => error.set(Some(value.to_string())),
                }
                busy.set(false);
            });
            move || cancelled.set(true)
        });
    }
    let submit = {
        let search = search.clone();
        let query = query.clone();
        let filter = filter.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            search.set(Search {
                query: query.trim().to_owned(),
                state: (*filter).clone(),
                offset: 0,
                revision: search.revision.wrapping_add(1),
            });
        })
    };
    let onfilter = {
        let filter = filter.clone();
        Callback::from(move |event: Event| {
            filter.set(event.target_unchecked_into::<HtmlSelectElement>().value())
        })
    };
    let page = |next: bool| {
        let search = search.clone();
        Callback::from(move |_: MouseEvent| {
            let mut request = (*search).clone();
            request.offset = if next {
                request.offset.saturating_add(PAGE_SIZE)
            } else {
                request.offset.saturating_sub(PAGE_SIZE)
            };
            search.set(request);
        })
    };
    html! {
        <section class="space-y-3 rounded-xl border border-line p-4">
            <h4 class="flex items-center gap-2 font-medium"><Icon data={IconData::LUCIDE_HISTORY} width="18" height="18" />{"Refinement history"}</h4>
            <p class="text-xs text-muted">{"Previously attempted jobs, newest updates first. Expand changes and events for the recorded details. Pending jobs that have never run appear in Queue instead."}</p>
            <form class="flex flex-wrap gap-2" onsubmit={submit}>
                <input class={FIELD} aria-label="History search" placeholder="Headword or entry:ID" value={(*query).clone()} oninput={field_change(query.clone())} />
                <select class={FIELD} aria-label="Job state" onchange={onfilter} value={(*filter).clone()}>
                    {for [("", "All attempted jobs"), ("completed", "Completed"), ("failed", "Failed"), ("deferred", "Deferred"), ("retry_scheduled", "Retry scheduled"), ("running", "Running"), ("pending", "Pending retry"), ("cancelled", "Cancelled")].into_iter().map(|(value, label)| html! { <option value={value}>{label}</option> })}
                </select>
                <button class={BUTTON} type="submit" disabled={query.trim().len() > 120}>
                    <Icon data={IconData::LUCIDE_SEARCH} width="16" height="16" />{"Search / refresh"}
                </button>
            </form>
            if *busy { <p role="status" class="text-sm text-muted">{"Loading history…"}</p> }
            if let Some(error) = &*error { <p role="alert" class="text-sm text-danger">{error}</p> }
            if let Some(history) = &*data {
                {render(history)}
            }
            <div class="flex items-center justify-between gap-2 border-t border-line pt-3">
                <button type="button" class={BUTTON} onclick={page(false)} disabled={*busy || search.offset == 0}><Icon data={IconData::LUCIDE_ARROW_LEFT} width="16" height="16" />{"Previous"}</button>
                <span class="text-xs text-muted">{format!("Page {}", search.offset / PAGE_SIZE + 1)}</span>
                <button type="button" class={BUTTON} onclick={page(true)} disabled={*busy || !data.as_ref().is_some_and(|value| value.has_more)}>{"Next"}<Icon data={IconData::LUCIDE_ARROW_RIGHT} width="16" height="16" /></button>
            </div>
        </section>
    }
}

fn render(history: &RefinementHistory) -> Html {
    html! {
        <div class="space-y-4 text-sm">
            <div class="overflow-x-auto"><table class="w-full text-left"><thead><tr class="border-b border-line"><th class="p-2">{"Target"}</th><th class="p-2">{"State"}</th><th class="p-2">{"Attempts"}</th><th class="p-2">{"Priority"}</th><th class="p-2">{"Error"}</th></tr></thead><tbody>{for history.jobs.iter().map(|job| html! { <tr class="border-b border-line align-top"><td class="p-2">{format!("{} {}", job.target, job.simplified.as_deref().unwrap_or(""))}</td><td class="p-2">{&job.state}</td><td class="p-2">{job.attempts}</td><td class="p-2">{job.priority}</td><td class="p-2 break-words">{job.error.as_deref().unwrap_or("—")}</td></tr> })}</tbody></table></div>
            {if history.jobs.is_empty() { html! { <p class="text-muted">{"No matching attempted jobs"}</p> } } else { Html::default() }}
            <h5 class="font-medium">{"Recent attempts on this page (up to 64)"}</h5>
            {for history.attempts.iter().map(|attempt| html! { <div class="rounded-lg border border-line p-2"><p class="font-medium">{format!("{} · attempt {} · {}", attempt.target, attempt.attempt, attempt.state)}</p><p class="text-muted">{attempt.latency_ms.map(|ms| format!("{ms} ms")).unwrap_or_else(|| "In progress".into())}</p><p>{attempt.error.as_deref().unwrap_or("")}</p></div> })}
            <h5 class="font-medium">{"Recorded changes on this page (up to 64)"}</h5>
            {for history.changes.iter().map(|change| html! { <details class="rounded-lg border border-line p-3"><summary class="cursor-theme-pointer">{format!("Change {} · {} · revision {} → {}", change.id, change.target, change.previous_revision, change.new_revision)}</summary><p class="mt-2 text-muted">{format!("{} · {}", change.attribution.model, change.attribution.contract)}</p><p class="mt-2">{&change.changes.rationale}</p><pre class="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words text-xs">{serde_json::to_string_pretty(&change.changes).unwrap_or_default()}</pre>{for change.attribution.supplementary.iter().map(|evidence| html! { <p class="mt-2 break-words text-xs">{format!("{} · {} · {} · {} records", evidence.provider, evidence.query, evidence.origin, evidence.entry_count)}</p> })}</details> })}
            <h5 class="font-medium">{"Recorded events on this page (up to 128)"}</h5>
            {for history.events.iter().map(|event| html! { <details class="rounded-lg border border-line p-2"><summary class="cursor-theme-pointer">{format!("{} · {} · {}", event.target, event.attempt, event.stage)}</summary><pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-words text-xs">{&event.payload}</pre></details> })}
        </div>
    }
}
