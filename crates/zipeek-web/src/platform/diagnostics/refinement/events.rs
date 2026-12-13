use super::{BUTTON, FIELD, ICON_BUTTON, activity::{event_icon, stage_label, time_label}, field_change};
use crate::{platform::service_hooks::use_refinement_service, shared::ui::TechnicalDetails};
use gloo::timers::future::TimeoutFuture;
use js_sys::Date;
use wasm_bindgen::JsValue;
use serde_json::{Value, from_str, to_string_pretty};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::{Callback, Event, Html, MouseEvent, Properties, SubmitEvent, TargetCast, classes, function_component, html, use_effect_with, use_state, use_state_eq};
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{DEFAULT_HISTORY_PAGE_SIZE, HistoryEvent, HistoryRequest, HistoryView, RefinementHistory, WorkerStatus};
use zipeek_ui::{button::{Button, ButtonKind}, display::duration_label, input::{SelectField, TextField}, layout::{DisclosurePanel, PanelStyle}, navigation::{PageStepper, Segment}, typography::Typography};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Live,
    Recorded,
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub worker: Option<WorkerStatus>,
    pub stale: bool,
}

#[function_component(EventsPanel)]
pub fn events_panel(props: &Props) -> Html {
    let scope = use_state_eq(|| Scope::Live);
    let on_select = {
        let scope = scope.clone();
        Callback::from(move |value: Scope| scope.set(value))
    };
    html! {
        <section class={PanelStyle::Standard.class()} data-refinement-events="">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h4 class="flex items-center gap-2 font-medium"><Icon data={IconData::LUCIDE_LIST} width="18" height="18" />{"Refinement events"}</h4>
                <EventScopeSelector selected={*scope} on_select={on_select} />
            </div>
            if *scope == Scope::Live {
                <LiveEvents worker={props.worker.clone()} stale={props.stale} />
            } else {
                <RecordedEvents />
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct EventScopeSelectorProps {
    selected: Scope,
    on_select: Callback<Scope>,
}

#[function_component(EventScopeSelector)]
fn event_scope_selector(props: &EventScopeSelectorProps) -> Html {
    let segments = [(Scope::Live, "Live run"), (Scope::Recorded, "Recorded history")]
        .into_iter()
        .map(|(value, label)| {
            let selected = props.selected == value;
            let class = classes!(BUTTON, selected.then_some("bg-raised"));
            let on_select = {
                let callback = props.on_select.clone();
                Callback::from(move |_: MouseEvent| callback.emit(value))
            };
            html! {
                <Segment {selected} {class} {on_select}>
                    <>{label}</>
                </Segment>
            }
        });
    html! {
        <nav class="flex flex-wrap gap-1" aria-label="Event scope">
            {for segments}
        </nav>
    }
}

#[function_component(LiveEvents)]
fn live_events(props: &Props) -> Html {
    let page = use_state_eq(|| 0_usize);
    let size = DEFAULT_HISTORY_PAGE_SIZE as usize;
    let count = props.worker.as_ref().map_or(0, |worker| worker.events.len());
    let pages = count.div_ceil(size).max(1);
    let current = (*page).min(pages - 1);
    let previous = { let page = page.clone(); Callback::from(move |_: MouseEvent| page.set(current.saturating_sub(1))) };
    let next = { let page = page.clone(); Callback::from(move |_: MouseEvent| page.set((current + 1).min(pages - 1))) };
    html! {
        <div class="space-y-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class={Typography::BodyMuted.class()}>{"Latest 32 worker events, including service lifecycle activity."}</p>
                <div class="flex items-center gap-1.5">
                    <PageStepper button_class={classes!(ICON_BUTTON)} on_previous={previous} on_next={next} previous_disabled={current == 0} next_disabled={current + 1 >= pages}>
                        <span class="text-xs tabular-nums text-muted">{format!("{} / {}", current + 1, pages)}</span>
                    </PageStepper>
                </div>
            </div>
            if props.stale { <p role="status" class="text-sm text-warning">{"Live status unavailable; showing last received events."}</p> }
            if let Some(worker) = props.worker.as_ref().filter(|worker| !worker.events.is_empty()) {
                {for worker.events.iter().rev().skip(current * size).take(size).map(|event| event_row(&event.stage, &event.detail, time_label(event.timestamp_ms), None, html! { <p class="mt-2 whitespace-pre-wrap break-words text-sm text-muted">{&event.detail}</p> }))}
            } else {
                <p class={Typography::BodyMuted.class()}>{"No live events"}</p>
            }
        </div>
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct Search {
    query: String,
    stage: String,
    offset: u32,
    revision: u32,
}

#[derive(Properties, PartialEq)]
pub(super) struct RecordedProps {
    #[prop_or_default]
    pub target: Option<String>,
}

#[function_component(RecordedEvents)]
pub(super) fn recorded_events(props: &RecordedProps) -> Html {
    let service = use_refinement_service();
    let query = use_state_eq(String::new);
    let search = use_state_eq(Search::default);
    let data = use_state(|| None::<RefinementHistory>);
    let busy = use_state_eq(|| true);
    let error = use_state_eq(|| None::<String>);
    {
        let data = data.clone();
        let busy = busy.clone();
        let error = error.clone();
        use_effect_with((props.target.clone(), (*search).clone()), move |(target, search)| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            let request = HistoryRequest {
                view: HistoryView::Events, target: target.clone(), query: search.query.clone(),
                state: (!search.stage.is_empty()).then(|| search.stage.clone()),
                limit: DEFAULT_HISTORY_PAGE_SIZE, offset: search.offset,
            };
            let live = search.offset == 0;
            data.set(None);
            busy.set(true);
            error.set(None);
            spawn_local(async move {
                while !active.get() {
                    let result = service.history(request.clone()).await;
                    if active.get() { return; }
                    match result {
                        Ok(value) => { data.set(Some(value)); error.set(None); }
                        Err(issue) => error.set(Some(issue.to_string())),
                    }
                    busy.set(false);
                    if !live { break; }
                    TimeoutFuture::new(2500).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    let submit = {
        let query = query.clone(); let search = search.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            let value = query.trim();
            if value.len() <= 120 { search.set(Search { query: value.to_owned(), offset: 0, revision: search.revision.wrapping_add(1), ..(*search).clone() }); }
        })
    };
    let filter = {
        let search = search.clone();
        Callback::from(move |event: Event| search.set(Search { stage: event.target_unchecked_into::<HtmlSelectElement>().value(), offset: 0, ..(*search).clone() }))
    };
    let page = |forward: bool| {
        let search = search.clone();
        Callback::from(move |_: MouseEvent| search.set(Search { offset: if forward { search.offset.saturating_add(DEFAULT_HISTORY_PAGE_SIZE) } else { search.offset.saturating_sub(DEFAULT_HISTORY_PAGE_SIZE) }, ..(*search).clone() }))
    };
    html! {
        <div class="space-y-2" aria-label="Recorded refinement events">
            <p class={Typography::BodyMuted.class()}>{"Persistent job events, newest first. The first page refreshes automatically; older pages remain stable until refreshed. The database retains approximately 10,000 events."}</p>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <form class="flex flex-wrap items-center gap-2" onsubmit={submit}>
                    if props.target.is_none() {
                        <TextField class={FIELD} label="Search event entries" placeholder="Headword or entry ID" value={(*query).clone()} on_input={field_change(query.clone())} />
                    }
                    <SelectField class={FIELD} label="Filter event stage" value={search.stage.clone()} on_change={filter}>
                        <option value="">{"All stages"}</option>
                        {for ["category_prefetch", "search_lexical_categories", "search_lexical_entries", "search_grammar_patterns", "source_provenance", "ai_result", "unchanged", "failure_context"].into_iter().map(|stage| html! { <option value={stage}>{stage_label(stage)}</option> })}
                    </SelectField>
                    <Button class={ICON_BUTTON} kind={ButtonKind::Submit} title="Search or refresh events" label="Search or refresh events" disabled={*busy || query.trim().len() > 120}><Icon data={IconData::LUCIDE_SEARCH} width="16" height="16" /></Button>
                </form>
                <nav class="flex items-center gap-1.5" aria-label="Event pagination">
                    <PageStepper button_class={classes!(ICON_BUTTON)} on_previous={page(false)} on_next={page(true)} previous_disabled={*busy || search.offset == 0} next_disabled={*busy || !data.as_ref().is_some_and(|value| value.has_more)}>
                        <span class="text-xs tabular-nums text-muted" aria-live="polite">{format!("Page {}", search.offset / DEFAULT_HISTORY_PAGE_SIZE + 1)}</span>
                    </PageStepper>
                </nav>
            </div>
            if *busy { <p role="status" class="text-sm text-muted">{"Loading events…"}</p> }
            if let Some(issue) = &*error { <p role="status" class="break-words text-sm text-warning">{format!("Could not refresh events: {issue}")}</p> }
            if let Some(history) = &*data {
                if history.events.is_empty() { <p class={Typography::BodyMuted.class()}>{"No recorded events match the filters."}</p> }
                {for history.events.iter().enumerate().map(|(index, event)| html! {
                    <div key={event.id.to_string()}>
                        if props.target.is_some() && (index == 0 || history.events[index - 1].attempt != event.attempt) {
                            <p class="pt-2 text-xs font-medium text-muted">{format!("Attempt {}", event.attempt)}</p>
                        }
                        {recorded_event(event, props.target.is_none())}
                    </div>
                })}
            }
        </div>
    }
}

fn snippet(value: &str) -> String {
    let mut chars = value.chars();
    let mut result: String = chars.by_ref().take(100).collect();
    if chars.next().is_some() { result.push('…'); }
    result
}

fn event_row(stage: &str, preview: &str, time: String, context: Option<String>, payload: Html) -> Html {
    html! {
        <DisclosurePanel class="border-b border-line py-2" summary_class="cursor-theme-pointer"
            summary={html! {
                <span class="flex min-w-0 flex-1 items-center gap-2">
                    <Icon data={event_icon(stage)} width="16" height="16" class="shrink-0 text-muted" />
                    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <span class="text-sm font-medium">{stage_label(stage)}</span>
                        <span class="truncate text-xs text-muted">{snippet(preview)}</span>
                    </span>
                    if let Some(context) = context { <span class="text-xs text-muted">{context}</span> }
                    <span class="text-xs tabular-nums text-muted">{time}</span>
                </span>
            }}>
            {payload}
        </DisclosurePanel>
    }
}

pub(super) fn recorded_event(event: &HistoryEvent, show_entry: bool) -> Html {
    let decoded = from_str::<Value>(&event.payload).ok();
    let mut preview = decoded.as_ref().and_then(|value| value.get("arguments")).map(Value::to_string).unwrap_or_else(|| event.payload.clone());
    if event.stage == "ai_result" {
        if let (Some(requests), Some(calls)) = (decoded.as_ref().and_then(|value| value.get("inference_requests")).and_then(Value::as_u64), decoded.as_ref().and_then(|value| value.get("tool_calls")).and_then(Value::as_u64)) {
            preview = format!("{requests} inference requests · {calls} successful tool calls");
        }
    }
    if let Some(count) = decoded.as_ref().and_then(|value| value.get("result_count")).and_then(Value::as_u64) { preview.push_str(&format!(" · {count} results")); }
    if let Some(ms) = decoded.as_ref().and_then(|value| value.get("elapsed_ms")).and_then(Value::as_u64) { preview.push_str(&format!(" · {}", duration_label(ms))); }
    let body = if event.stage == "failure_context" { failure_context(&event.payload) } else { html! { <pre class="mt-2 whitespace-pre-wrap break-words text-xs">{format_payload(&event.payload)}</pre> } };
    let context = show_entry.then(|| format!("{} · Attempt {}", event.headword.as_deref().unwrap_or("Source record"), event.attempt));
    let date = Date::new(&JsValue::from_f64(event.timestamp_ms as f64));
    let time = format!("{:04}-{:02}-{:02} {}", date.get_full_year(), date.get_month() + 1, date.get_date(), time_label(event.timestamp_ms));
    event_row(&event.stage, &preview, time, context, html! {
        <>
            {body}
            if show_entry { <TechnicalDetails code="REFINEMENT_TARGET" details={event.target.clone()} /> }
        </>
    })
}

fn format_payload(payload: &str) -> String {
    from_str::<Value>(payload).ok().and_then(|value| to_string_pretty(&value).ok()).unwrap_or_else(|| payload.to_owned())
}

fn failure_context(payload: &str) -> Html {
    let Ok(value) = from_str::<Value>(payload) else { return html! { <p>{payload}</p> }; };
    let class = value.get("class").and_then(Value::as_str).unwrap_or("Unknown");
    let stage = value.get("stage").and_then(Value::as_str).unwrap_or("Unknown").replace('_', " ");
    let elapsed = value.get("elapsed_ms").and_then(Value::as_u64).map(duration_label).unwrap_or_default();
    let deadline = value.get("deadline_seconds").and_then(Value::as_u64).map(|seconds| duration_label(seconds.saturating_mul(1000))).unwrap_or_default();
    html! {
        <div class="mt-2 space-y-2">
            <dl class="grid grid-cols-2 gap-2 text-sm">
                <dt class="text-muted">{"Failure category"}</dt><dd>{class}</dd>
                <dt class="text-muted">{"Stage"}</dt><dd>{stage}</dd>
                <dt class="text-muted">{"Job elapsed"}</dt><dd>{elapsed}</dd>
                <dt class="text-muted">{"AI session budget"}</dt><dd>{deadline}</dd>
            </dl>
            <TechnicalDetails code="REFINEMENT_FAILURE_CONTEXT" details={format_payload(payload)} />
        </div>
    }
}
