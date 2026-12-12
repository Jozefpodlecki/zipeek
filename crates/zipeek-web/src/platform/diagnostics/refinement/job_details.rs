use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::refinement::{HistoryRequest, HistoryView, RefinementHistory};
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::navigation::{PageStepper, Segment};

use super::{BUTTON, errors::DiagnosticIssue};
use crate::{
    platform::service_hooks::use_refinement_service,
    shared::ui::{Drawer, TechnicalDetails},
};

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
            Self::Events => history.events.len(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub target: String,
    pub view: HistoryView,
    pub on_close: Callback<()>,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(JobDetails)]
pub fn job_details(props: &Props) -> Html {
    let service = use_refinement_service();
    let history = use_state(|| None::<RefinementHistory>);
    let failed = use_state_eq(|| false);
    let tab = use_state_eq(|| DetailTab::Attempts);
    let offset = use_state_eq(|| 0_usize);
    {
        let history = history.clone();
        let failed = failed.clone();
        let on_error = props.on_error.clone();
        use_effect_with((props.target.clone(), props.view), move |(target, view)| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            let request = HistoryRequest {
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
                let result = service.history(request).await;
                if active.get() {
                    return;
                }
                match result {
                    Ok(value) => history.set(Some(value)),
                    Err(error) => {
                        failed.set(true);
                        on_error.emit(DiagnosticIssue::new(
                            "REFINEMENT_DETAILS",
                            "Could not load job details",
                            error.to_string(),
                        ));
                    }
                }
            });
            move || cancelled.set(true)
        });
    }
    let title = history
        .as_ref()
        .and_then(|data| data.jobs.first())
        .and_then(|job| job.simplified.as_ref())
        .map_or_else(
            || props.target.clone(),
            |word| format!("{word} · {}", props.target),
        );
    const DETAIL_PAGE_SIZE: usize = 10;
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
        <Drawer {title} on_close={props.on_close.clone()}>
            if *failed {
                <p role="status" class="text-sm text-muted">{"Could not load details. See Errors."}</p>
            } else if let Some(data) = &*history {
                if let Some(job) = data.jobs.first() {
                    <div class="mb-3 flex flex-wrap items-center justify-between gap-2 text-sm">
                        <span>{job.state.replace('_', " ")}</span>
                        <span class="text-muted">{format!("{} attempts", job.attempts)}</span>
                    </div>
                    if let Some(error) = &job.error {
                        <div class="mb-3 text-sm text-danger">
                            <p class="break-words">{error}</p>
                            <TechnicalDetails code="REFINEMENT_JOB" details={error.clone()} />
                        </div>
                    }
                    <div class="mb-3 flex flex-wrap gap-2">
                        {for [(DetailTab::Attempts, "Attempts"), (DetailTab::Changes, "Changes"), (DetailTab::Events, "Events")].into_iter().map(|(value, label)| {
                            let selected = *tab == value;
                            let tab = tab.clone();
                            let offset = offset.clone();
                            html! {
                                <Segment selected={selected} class={classes!(BUTTON, selected.then_some("bg-raised"))}
                                    on_select={Callback::from(move |_: MouseEvent| { offset.set(0); tab.set(value); })}>
                                    <>{label}</>
                                </Segment>
                            }
                        })}
                    </div>
                    {if tab.count(data) == 0 {
                        html! { <p class="text-sm text-muted">{"No records"}</p> }
                    } else {
                        html! {
                            <>
                                <div class="mb-2 flex items-center justify-end gap-2">
                                    <PageStepper button_class={classes!(BUTTON)} on_previous={page(false)} on_next={page(true)}
                                        previous_disabled={*offset == 0} next_disabled={offset.saturating_add(DETAIL_PAGE_SIZE) >= tab.count(data)}>
                                        <span class="text-xs text-muted">{format!("Page {}", *offset / DETAIL_PAGE_SIZE + 1)}</span>
                                    </PageStepper>
                                </div>
                                <div class="space-y-2 text-sm">{render_page(data, *tab, *offset, DETAIL_PAGE_SIZE)}</div>
                            </>
                        }
                    }}
                } else {
                    <p class="text-sm text-muted">{"Job no longer available"}</p>
                }
            } else {
                <p role="status" class="text-sm text-muted">{"Loading…"}</p>
            }
        </Drawer>
    }
}

fn render_page(history: &RefinementHistory, tab: DetailTab, offset: usize, size: usize) -> Html {
    match tab {
        DetailTab::Attempts => html! {
            {for history.attempts.iter().skip(offset).take(size).map(|attempt| html! {
                <div class="space-y-1 rounded-lg border border-line p-3">
                    <div class="flex flex-wrap justify-between gap-2">
                        <span class="font-medium">{format!("Attempt {} · {}", attempt.attempt, attempt.state.replace('_', " "))}</span>
                        if let Some(ms) = attempt.latency_ms { <span class="text-xs text-muted">{format!("{ms} ms")}</span> }
                    </div>
                    if let Some(error) = &attempt.error {
                        <p class="break-words text-danger">{error}</p>
                        <TechnicalDetails code="REFINEMENT_ATTEMPT" details={error.clone()} />
                    }
                </div>
            })}
        },
        DetailTab::Changes => html! {
            {for history.changes.iter().skip(offset).take(size).map(|change| html! {
                <DisclosurePanel class="rounded-lg border border-line p-3" summary_class="cursor-theme-pointer"
                    summary={html! { {format!("Change {} · revision {} → {}", change.id, change.previous_revision, change.new_revision)} }}>
                    <p class="mt-2 text-muted">{format!("{} · {}", change.attribution.model, change.attribution.contract)}</p>
                    <p class="mt-2">{&change.changes.rationale}</p>
                    <pre class="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words text-xs">{serde_json::to_string_pretty(&change.changes).unwrap_or_default()}</pre>
                    {for change.attribution.supplementary.iter().map(|evidence| html! {
                        <p class="mt-2 break-words text-xs">{format!("{} · {} · {} · {} records", evidence.provider, evidence.query, evidence.origin, evidence.entry_count)}</p>
                    })}
                </DisclosurePanel>
            })}
        },
        DetailTab::Events => html! {
            {for history.events.iter().skip(offset).take(size).map(|event| html! {
                <DisclosurePanel class="rounded-lg border border-line p-2" summary_class="cursor-theme-pointer"
                    summary={html! { {format!("Attempt {} · {}", event.attempt, event.stage.replace('_', " "))} }}>
                    <pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-words text-xs">{&event.payload}</pre>
                </DisclosurePanel>
            })}
        },
    }
}
