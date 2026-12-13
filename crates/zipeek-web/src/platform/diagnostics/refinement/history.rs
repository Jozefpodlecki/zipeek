use std::{cell::Cell, rc::Rc};

use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::{Callback, Event, Html, MouseEvent, Properties, SubmitEvent, TargetCast, classes, function_component, html, use_effect_with, use_state, use_state_eq};
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{
    DEFAULT_HISTORY_PAGE_SIZE, HistoryRequest, HistoryView, MAX_HISTORY_PAGE_SIZE,
    RefinementHistory,
};
use zipeek_ui::button::{Button, ButtonKind, IconButton};
use zipeek_ui::display::DataTable;
use zipeek_ui::input::{SelectField, TextField};
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::navigation::PageStepper;

use super::{FIELD, ICON_BUTTON, errors::DiagnosticIssue, field_change, job_details::JobDetails, job_state::{JobStateIndicator, state_label}};
use crate::platform::service_hooks::use_refinement_service;

#[derive(Clone, PartialEq, Eq)]
struct Search {
    query: String,
    state: String,
    offset: u32,
    page_size: u32,
    revision: u32,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            query: String::new(),
            state: String::new(),
            offset: 0,
            page_size: DEFAULT_HISTORY_PAGE_SIZE,
            revision: 0,
        }
    }
}

impl Search {
    fn request(&self, view: HistoryView) -> HistoryRequest {
        HistoryRequest {
            view,
            target: None,
            query: self.query.clone(),
            state: (!self.state.is_empty()).then(|| self.state.clone()),
            limit: self.page_size,
            offset: self.offset,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub view: HistoryView,
    pub active: bool,
    pub live: bool,
    #[prop_or_default]
    pub refresh_revision: u32,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(JobList)]
pub fn job_list(props: &Props) -> Html {
    let service = use_refinement_service();
    let query = use_state_eq(String::new);
    let search = use_state_eq(Search::default);
    let data = use_state(|| None::<Rc<RefinementHistory>>);
    let busy = use_state_eq(|| true);
    let failed = use_state_eq(|| None::<String>);
    let selected = use_state_eq(|| None::<String>);
    {
        let data = data.clone();
        let busy = busy.clone();
        let failed = failed.clone();
        let on_error = props.on_error.clone();
        use_effect_with(
            (
                props.active,
                props.live,
                props.view,
                (*search).clone(),
                props.refresh_revision,
            ),
            move |(visible, live, view, search, _)| {
                let cancelled = Rc::new(Cell::new(false));
                if *visible {
                    let active = cancelled.clone();
                    let request = search.request(*view);
                    let repeat = *live;
                    busy.set(true);
                    failed.set(None);
                    data.set(None);
                    spawn_local(async move {
                        let mut last_error = None::<String>;
                        while !active.get() {
                            let result = service.history(request.clone()).await;
                            if active.get() {
                                return;
                            }
                            match result {
                                Ok(value) => {
                                    data.set(Some(Rc::new(value)));
                                    failed.set(None);
                                    last_error = None;
                                }
                                Err(error) => {
                                    let detail = error.to_string();
                                    failed.set(Some(detail.clone()));
                                    if last_error.as_ref() != Some(&detail) {
                                        on_error.emit(DiagnosticIssue::new(
                                            "REFINEMENT_LIST",
                                            "Could not refresh refinement jobs",
                                            detail.clone(),
                                        ).inline());
                                        last_error = Some(detail);
                                    }
                                }
                            }
                            busy.set(false);
                            if !repeat {
                                break;
                            }
                            TimeoutFuture::new(2500).await;
                        }
                    });
                }
                move || cancelled.set(true)
            },
        );
    }
    let submit = {
        let search = search.clone();
        let query = query.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if query.trim().len() > 120 {
                return;
            }
            search.set(Search {
                query: query.trim().to_owned(),
                offset: 0,
                revision: search.revision.wrapping_add(1),
                ..(*search).clone()
            });
        })
    };
    let onfilter = {
        let search = search.clone();
        Callback::from(move |event: Event| {
            let state = event.target_unchecked_into::<HtmlSelectElement>().value();
            search.set(Search {
                state,
                offset: 0,
                ..(*search).clone()
            });
        })
    };
    let on_page_size = {
        let search = search.clone();
        Callback::from(move |event: Event| {
            let value = event.target_unchecked_into::<HtmlSelectElement>().value();
            if let Ok(page_size) = value.parse::<u32>()
                && [DEFAULT_HISTORY_PAGE_SIZE, 20, MAX_HISTORY_PAGE_SIZE].contains(&page_size)
            {
                search.set(Search {
                    page_size,
                    offset: 0,
                    ..(*search).clone()
                });
            }
        })
    };
    let page = |next: bool| {
        let search = search.clone();
        Callback::from(move |_: MouseEvent| {
            let mut request = (*search).clone();
            request.offset = if next {
                request.offset.saturating_add(request.page_size)
            } else {
                request.offset.saturating_sub(request.page_size)
            };
            search.set(request);
        })
    };
    let first_page = {
        let search = search.clone();
        Callback::from(move |_: MouseEvent| {
            search.set(Search { offset: 0, ..(*search).clone() });
        })
    };
    let show = {
        let selected = selected.clone();
        Callback::from(move |target: String| selected.set(Some(target)))
    };
    let close = {
        let selected = selected.clone();
        Callback::from(move |_: ()| selected.set(None))
    };
    let states: &[&str] = match props.view {
        HistoryView::Queue => &["", "pending", "running", "retry_scheduled", "blocked"],
        _ => &["", "completed", "failed", "deferred", "blocked", "retry_scheduled", "running", "pending", "cancelled", "stale"],
    };
    let label = match props.view {
        HistoryView::Queue => "Queued jobs",
        HistoryView::Attempted => "History",
        HistoryView::Errors => "Job failures",
        HistoryView::Events => "Events",
    };
    let search_label = format!("{label} search");
    let filter_label = format!("{label} state");
    let page_size_label = format!("{label} page size");
    html! {
        <section class={PanelStyle::Standard.class()} aria-label={label}>
            <div hidden={selected.is_some()} class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <form class="flex min-w-0 flex-wrap items-center gap-2" onsubmit={submit}>
                    <TextField class={FIELD} label={search_label} placeholder="Headword or entry:ID"
                        value={(*query).clone()} on_input={field_change(query.clone())} />
                    <SelectField class={FIELD} label={filter_label} on_change={onfilter} value={search.state.clone()}>
                        {for states.iter().map(|&value| html! {
                            <option value={value} selected={search.state == value}>{if value.is_empty() { "All states" } else { state_label(value) }}</option>
                        })}
                    </SelectField>
                    <Button class={ICON_BUTTON} kind={ButtonKind::Submit} label="Search or refresh jobs" title="Search or refresh jobs"
                        disabled={*busy || query.trim().len() > 120}>
                        <Icon data={IconData::LUCIDE_SEARCH} width="16" height="16" />
                    </Button>
                </form>
                <nav class="flex items-center gap-1.5" aria-label="Job pagination">
                    <SelectField class="min-h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                        label={page_size_label} title="Rows per page" on_change={on_page_size}
                        value={search.page_size.to_string()} disabled={*busy}>
                        {for [DEFAULT_HISTORY_PAGE_SIZE, 20, MAX_HISTORY_PAGE_SIZE].into_iter().map(|size| html! {
                            <option value={size.to_string()} selected={search.page_size == size}>{size}</option>
                        })}
                    </SelectField>
                    <IconButton class={ICON_BUTTON} icon={IconData::LUCIDE_CHEVRONS_LEFT} label="First page" title="First page"
                        disabled={*busy || search.offset == 0} on_click={first_page} />
                    <PageStepper button_class={classes!(ICON_BUTTON)} on_previous={page(false)} on_next={page(true)}
                        previous_disabled={*busy || search.offset == 0}
                        next_disabled={*busy || !data.as_ref().is_some_and(|value| value.has_more)}>
                        <span class="min-w-8 text-center text-xs tabular-nums text-muted" aria-live="polite" title={format!("Page {}", search.offset / search.page_size + 1)}>
                            <span class="sr-only">{"Page "}</span>{search.offset / search.page_size + 1}
                        </span>
                    </PageStepper>
                </nav>
            </div>
            if *busy {
                <p role="status" class="text-sm text-muted">{"Loading…"}</p>
            }
            if let Some(error) = &*failed {
                <div role="status" class="space-y-1 rounded-lg border border-line p-2 text-sm">
                    <p class="font-medium text-warning">{if data.is_some() { "Refresh failed · showing last results" } else { "Could not load jobs" }}</p>
                    <p class="break-words text-xs text-muted">{error}</p>
                </div>
            }
            if !*busy {
                if let Some(history) = &*data {
                    <JobTable history={history.clone()} view={props.view} on_select={show} />
                }
            }
            </div>
            if props.active {
                if let Some(target) = &*selected {
                    <JobDetails key={target.clone()} target={target.clone()} view={props.view}
                        on_close={close} on_error={props.on_error.clone()} />
                }
            }
        </section>
    }
}

#[derive(Properties)]
struct JobTableProps {
    history: Rc<RefinementHistory>,
    view: HistoryView,
    on_select: Callback<String>,
}

impl PartialEq for JobTableProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.history, &other.history)
            && self.view == other.view
            && self.on_select == other.on_select
    }
}

#[function_component(JobTable)]
fn job_table(props: &JobTableProps) -> Html {
    let show_error = props.view == HistoryView::Errors;
    let show_priority = props.view == HistoryView::Queue;
    if props.history.jobs.is_empty() {
        return html! { <p class="py-3 text-sm text-muted">{"No matching jobs"}</p> };
    }
    html! {
        <div class="overflow-x-auto">
            <DataTable class="w-full text-left text-sm">
                <thead><tr class="border-b border-line">
                    <th class="p-2">{"Target"}</th><th class="w-16 p-2 text-center">{"State"}</th>
                    <th class="p-2 text-right">{"Attempts"}</th>
                    if show_priority { <th class="p-2 text-right">{"Priority"}</th> }
                    if show_error { <th class="p-2">{"Error"}</th> }
                    <th class="p-2"><span class="sr-only">{"Details"}</span></th>
                </tr></thead>
                <tbody>
                    {for props.history.jobs.iter().map(|job| {
                        let target = job.target.clone();
                        let select = props.on_select.clone();
                        let on_click = Callback::from(move |_: MouseEvent| select.emit(target.clone()));
                        let details_label = format!("View {} ({})", job.target, state_label(&job.state));
                        html! {
                            <tr key={job.target.clone()} class="border-b border-line align-middle">
                                <td class="p-2">
                                    if let Some(word) = &job.simplified {
                                        <div class="font-medium">{word}</div>
                                        <div class="text-xs text-muted">{&job.target}</div>
                                    } else {
                                        {&job.target}
                                    }
                                </td>
                                <td class="p-2 text-center"><JobStateIndicator state={job.state.clone()} /></td>
                                <td class="p-2 text-right tabular-nums">{job.attempts}</td>
                                if show_priority { <td class="p-2 text-right tabular-nums">{job.priority}</td> }
                                if show_error {
                                    <td class="max-w-64 p-2"><p class="line-clamp-2 break-words text-xs text-danger">{job.error.as_deref().unwrap_or("—")}</p></td>
                                }
                                <td class="p-2 text-right">
                                    <IconButton class={ICON_BUTTON} label={details_label.clone()} title={details_label} on_click={on_click}
                                        icon={IconData::LUCIDE_CHEVRON_RIGHT} />
                                </td>
                            </tr>
                        }
                    })}
                </tbody>
            </DataTable>
        </div>
    }
}
