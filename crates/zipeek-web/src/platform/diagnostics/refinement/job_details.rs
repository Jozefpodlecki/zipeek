use super::{diagnostic_info::DiagnosticInfo, difficulty_details::DifficultyDetails};
use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use gloo::timers::{callback::Interval, future::TimeoutFuture};
use js_sys::Date;
use yew::prelude::*;
use zipeek_ui::display::duration_label;
use zipeek_ui::button::Button;
use yew_icons::{Icon, IconData};
use serde_json::to_string_pretty;
use zipeek_db::refinement::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::navigation::*;

use super::{BUTTON, ICON_BUTTON, errors::DiagnosticIssue, events::RecordedEvents, job_state::JobStateIndicator};
use crate::{platform::service_hooks::use_refinement_service, shared::ui::use_scroller};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DetailTab {
    Attempts,
    Changes,
    Events,
}

impl DetailTab {
    fn count(self, history: &RefinementHistory) -> usize {
        match self {
            Self::Attempts => history.attempts.len(),
            Self::Changes => history.changes.len(),
            Self::Events => 0,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub target: String,
    pub view: HistoryView,
    pub on_close: Callback<()>,
    pub on_error: Callback<DiagnosticIssue>,
    #[prop_or(true)]
    pub scroll_page: bool,
}

#[function_component(JobDetails)]
pub fn job_details(props: &Props) -> Html {
    let service = use_refinement_service();
    let scroller = use_scroller();
    use_effect_with((props.target.clone(), props.scroll_page), move |(_, scroll_page)| {
        if *scroll_page {
            scroller.to_top();
        }
    });
    let history = use_state(|| None::<RefinementHistory>);
    let failed = use_state_eq(|| false);
    let tab = use_state_eq(|| DetailTab::Attempts);
    let offset = use_state_eq(|| 0_usize);
    let clock = use_state_eq(|| Date::now() as u64);
    {
        let clock = clock.clone();
        let running = history.as_ref().and_then(|value| value.jobs.first()).is_some_and(|job| job.state == "running") && !*failed;
        use_effect_with(running, move |running| {
            clock.set(Date::now() as u64);
            let interval = (*running).then(|| Interval::new(1000, move || clock.set(Date::now() as u64)));
            move || drop(interval)
        });
    }
    {
        let history = history.clone();
        let failed = failed.clone();
        let on_error = props.on_error.clone();
        use_effect_with((props.target.clone(), props.view), move |(target, view)| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            let request = HistoryRequest {
                capability: None,
                view: *view,
                target: Some(target.clone()),
                query: String::new(),
                state: None,
                limit: 1,
                offset: 0,
            };
            history.set(None);
            failed.set(false);
            spawn_local(async move {
                let mut last_error = None::<String>;
                while !active.get() {
                let result = service.history(request.clone()).await;
                if active.get() {
                    return;
                }
                match result {
                    Ok(value) => { history.set(Some(value)); failed.set(false); last_error = None; },
                    Err(error) => {
                        failed.set(true);
                        let detail = error.to_string();
                        if last_error.as_ref() != Some(&detail) {
                            on_error.emit(DiagnosticIssue::new(
                                "REFINEMENT_DETAILS", "Could not load job details", detail.clone(),
                            ).inline());
                            last_error = Some(detail);
                        }
                    }
                }
                TimeoutFuture::new(2500).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    let changes_available = history.as_ref().is_some_and(|data| !data.changes.is_empty());
    {
        let tab = tab.clone();
        let offset = offset.clone();
        use_effect_with((changes_available, *tab), move |(available, selected)| {
            if !*available && *selected == DetailTab::Changes {
                tab.set(DetailTab::Attempts);
                offset.set(0);
            }
        });
    }
    let title = history
        .as_ref()
        .and_then(|data| data.jobs.first())
        .and_then(|job| job.simplified.as_ref())
        .map_or_else(
            || "Refinement job".to_owned(),
            |word| word.clone(),
        );
    const DETAIL_PAGE_SIZE: usize = 5;
    let page = |next: bool| {
        let offset = offset.clone();
        Callback::from(move |_: MouseEvent| {
            offset.set(if next {
                offset.saturating_add(DETAIL_PAGE_SIZE)
            } else {
                offset.saturating_sub(DETAIL_PAGE_SIZE)
            });
        })
    };
    html! {
        <section
            class="min-w-0 space-y-3"
            aria-label="Refinement job details"
        >
            <div class="flex flex-wrap items-center gap-3">
                <Button
                    class={ICON_BUTTON}
                    label="Back to job overview"
                    title="Back"
                    on_click={{ let close = props.on_close.clone(); Callback::from(move |_: MouseEvent| close.emit(())) }}
                >
                    <Icon
                        data={IconData::LUCIDE_ARROW_LEFT}
                        width="16"
                        height="16"
                    />
                </Button>
                <h3 class="text-lg font-semibold">{title}</h3>
                if let Some(job) = history.as_ref().and_then(|data| data.jobs.first()) {
                    <JobStateIndicator state={job.state.clone()} with_label=true />
                    <span class="text-xs text-muted">{job.capability.label()}</span>
                    if let Some(sense_id) = job.sense_id {
                        <span class="text-xs text-muted">
                            {format!("Sense #{sense_id}")}
                        </span>
                    }
                    <DiagnosticInfo
                        code="REFINEMENT_TARGET"
                        details={props.target.clone()}
                    />
                }
            </div>
            if *failed && history.is_none() {
                <p
                    role="status"
                    class="text-sm text-muted"
                >
                    {"Could not load details. See Errors."}
                </p>
            } else if let Some(data) = &*history {
                if *failed { <p role="status" class="text-sm text-warning">{"Refresh failed; showing last received details."}</p> }
                if let Some(job) = data.jobs.first() {
                    <div class="mb-3 flex flex-wrap items-center justify-between gap-2 text-sm">
                        <span class="text-muted">
                            {if job.state == "running" { format!("Current attempt: {}", job.attempts) } else { format!("Attempts: {}", job.attempts) }}
                        </span>
                        if let Some(attempt) = data.attempts.first() {
                            if job.state == "running" && attempt.attempt == job.attempts && attempt.latency_ms.is_none() && !*failed {
                                <span class="text-muted">
                                    {format!("Elapsed: {}", duration_label((*clock).saturating_sub(attempt.started_at_ms)))}
                                </span>
                            } else if let Some(ms) = attempt.latency_ms {
                                <span class="text-muted">
                                    {format!("Duration: {}", duration_label(ms))}
                                </span>
                            }
                        }
                    </div>

                    if job.outcome == Some(RefinementOutcome::Unchanged) {
                        <div class="rounded-lg border border-line p-3 space-y-1">
                            <p class="font-medium">
                                {"Completed without changes"}
                            </p>
                            <p class="break-words text-sm text-muted">
                                {job.rationale.as_deref().unwrap_or_default()}
                            </p>
                        </div>
                    }
                    if let Some(error) = &job.error {
                        <div class={classes!("mb-3", "text-sm", if job.state == "blocked" { "text-warning" } else { "text-danger" })}>
                            <div class="flex items-center gap-2">
                                <p class="min-w-0 flex-1 break-words">
                                    {error}
                                </p>
                                <DiagnosticInfo
                                    code="REFINEMENT_JOB"
                                    details={error.clone()}
                                />
                            </div>
                        </div>
                    }
                    if let Some(assessment) = &data.difficulty_assessment {
                        <DifficultyDetails assessment={assessment.clone()} />
                    } else if job.capability == RefinementCapability::Difficulty {
                        <p class="text-sm text-muted">
                            {"No difficulty assessment recorded for this target."}
                        </p>
                    }
                    <div class="mb-3 flex flex-wrap gap-2">
                        {for [(DetailTab::Attempts, IconData::LUCIDE_HISTORY, "Attempts"), (DetailTab::Changes, IconData::LUCIDE_LIST, "Changes"), (DetailTab::Events, IconData::LUCIDE_ACTIVITY, "Events")].into_iter().map(|(value, icon, label)| {
                            let disabled = value == DetailTab::Changes && !changes_available;
                            let selected = *tab == value && !disabled;
                            let tab = tab.clone();
                            let offset = offset.clone();
                            html! {
                                <Segment
                                    {selected}
                                    {disabled}
                                    class={classes!(BUTTON, selected.then_some("bg-raised"))}
                                    on_select={Callback::from(move |_: MouseEvent| { offset.set(0); tab.set(value); })}
                                >
                                    <Icon
                                        data={icon}
                                        width="16"
                                        height="16"
                                    />{label}
                                </Segment>
                            }
                        })}
                    </div>
                    if *tab == DetailTab::Events {
                        <RecordedEvents target={Some(props.target.clone())} />
                    } else {
                    {if tab.count(data) == 0 {
                        html! {
                            <p class="text-sm text-muted">
                                {if *tab == DetailTab::Changes { "No dictionary changes recorded for this job." } else { "No records" }}
                            </p>
                        }
                    } else {
                        html! {
                            <>
                                if tab.count(data) > DETAIL_PAGE_SIZE {
                                <div class="mb-2 flex items-center justify-end gap-2">
                                    <PageStepper
                                        button_class={classes!(ICON_BUTTON)}
                                        on_previous={page(false)}
                                        on_next={page(true)}
                                        previous_disabled={*offset == 0}
                                        next_disabled={offset.saturating_add(DETAIL_PAGE_SIZE) >= tab.count(data)}
                                    >
                                        <span
                                            class="text-xs tabular-nums text-muted"
                                            title="Page / total pages"
                                        >
                                            <span class="sr-only">
                                                {"Page "}
                                            </span>
                                            {format!("{} / {}", *offset / DETAIL_PAGE_SIZE + 1, tab.count(data).div_ceil(DETAIL_PAGE_SIZE))}
                                        </span>
                                    </PageStepper>
                                </div>
                                }
                                <div class="space-y-2 text-sm">
                                    {render_page(data, *tab, *offset, DETAIL_PAGE_SIZE)}
                                </div>
                            </>
                        }
                    }}
                    }
                } else {
                    <p class="text-sm text-muted">{"Job no longer available"}</p>
                }
            } else {
                <p
                    role="status"
                    class="text-sm text-muted"
                >{"Loading…"}</p>
            }
        </section>
    }
}

fn render_page(history: &RefinementHistory, tab: DetailTab, offset: usize, size: usize) -> Html {
    match tab {
        DetailTab::Attempts => html! {
            {for history.attempts.iter().skip(offset).take(size).map(|attempt| html! {
                <div class="space-y-1 rounded-lg border border-line p-2">
                    <div class="flex flex-wrap justify-between gap-2">
                        <span class="font-medium">
                            {format!("Attempt {} · {}", attempt.attempt, attempt.state.replace('_', " "))}
                        </span>
                        if let Some(ms) = attempt.latency_ms { <span class="text-xs text-muted" title={format!("{ms} ms")}>{duration_label(ms)}</span> }
                        if let Some(error) = &attempt.error { <DiagnosticInfo code="REFINEMENT_ATTEMPT" details={error.clone()} /> }
                    </div>
                    if let Some(error) = &attempt.error {
                        <p class="break-words text-danger">{error}</p>
                    }
                </div>
            })}
        },
        DetailTab::Changes => html! {
            {for history.changes.iter().skip(offset).take(size).map(|change| html! {
                <DisclosurePanel
                    class="rounded-lg border border-line p-3"
                    summary_class="cursor-theme-pointer"
                    summary={html! { {format!("Change {} · revision {} → {}", change.id, change.previous_revision, change.new_revision)} }}
                >
                    <p class="mt-2 text-muted">
                        {format!("{} · {}", change.attribution.model, change.attribution.contract)}
                    </p>
                    <p class="mt-2">{&change.changes.rationale}</p>
                    <pre class="mt-2 whitespace-pre-wrap break-all text-xs">
                        {to_string_pretty(&change.changes).unwrap_or_default()}
                    </pre>
                    {for change.attribution.supplementary.iter().map(|evidence| html! {
                        <p class="mt-2 break-words text-xs">
                            {format!("{} · {} · {} · {} records", evidence.provider, evidence.query, evidence.origin, evidence.entry_count)}
                        </p>
                    })}
                </DisclosurePanel>
            })}
        },
        DetailTab::Events => Html::default(),
    }
}
