use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{
    DEFAULT_HISTORY_PAGE_SIZE, HistoryRequest, HistoryView, MAX_HISTORY_PAGE_SIZE,
    RefinementHistory,
};
use zipeek_ui::button::{Button, ButtonKind};
use zipeek_ui::display::DataTable;
use zipeek_ui::input::{SelectField, TextField};
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::navigation::PageStepper;

use super::{BUTTON, FIELD, errors::DiagnosticIssue, field_change, job_details::JobDetails};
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
    #[prop_or_default]
    pub refresh_revision: u32,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(JobList)]
pub fn job_list(props: &Props) -> Html {
    let service = use_refinement_service();
    let query = use_state_eq(String::new);
    let filter = use_state_eq(String::new);
    let search = use_state_eq(Search::default);
    let data = use_state(|| None::<Rc<RefinementHistory>>);
    let busy = use_state_eq(|| true);
    let failed = use_state_eq(|| false);
    let selected = use_state_eq(|| None::<String>);
    {
        let data = data.clone();
        let busy = busy.clone();
        let failed = failed.clone();
        let on_error = props.on_error.clone();
        use_effect_with(
            (
                props.active,
                props.view,
                (*search).clone(),
                props.refresh_revision,
            ),
            move |(visible, view, search, _)| {
                let cancelled = Rc::new(Cell::new(false));
                if *visible {
                    let active = cancelled.clone();
                    let request = search.request(*view);
                    busy.set(true);
                    failed.set(false);
                    data.set(None);
                    spawn_local(async move {
                        let result = service.history(request).await;
                        if active.get() {
                            return;
                        }
                        match result {
                            Ok(value) => data.set(Some(Rc::new(value))),
                            Err(error) => {
                                failed.set(true);
                                on_error.emit(DiagnosticIssue::new(
                                    "REFINEMENT_LIST",
                                    "Could not load refinement jobs",
                                    error.to_string(),
                                ));
                            }
                        }
                        busy.set(false);
                    });
                }
                move || cancelled.set(true)
            },
        );
    }
    let submit = {
        let search = search.clone();
        let query = query.clone();
        let filter = filter.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if query.trim().len() > 120 {
                return;
            }
            search.set(Search {
                query: query.trim().to_owned(),
                state: (*filter).clone(),
                offset: 0,
                revision: search.revision.wrapping_add(1),
                ..(*search).clone()
            });
        })
    };
    let onfilter = {
        let filter = filter.clone();
        Callback::from(move |event: Event| {
            filter.set(event.target_unchecked_into::<HtmlSelectElement>().value());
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
    let show = {
        let selected = selected.clone();
        Callback::from(move |target: String| selected.set(Some(target)))
    };
    let close = {
        let selected = selected.clone();
        Callback::from(move |_: ()| selected.set(None))
    };
    let states: &[(&str, &str)] = match props.view {
        HistoryView::Queue => &[
            ("", "All states"),
            ("pending", "Pending"),
            ("running", "Running"),
            ("retry_scheduled", "Retry scheduled"),
        ],
        _ => &[
            ("", "All states"),
            ("completed", "Completed"),
            ("failed", "Failed"),
            ("deferred", "Deferred"),
            ("retry_scheduled", "Retry scheduled"),
            ("running", "Running"),
            ("pending", "Pending"),
            ("cancelled", "Cancelled"),
            ("stale", "Stale"),
        ],
    };
    let label = match props.view {
        HistoryView::Queue => "Queued jobs",
        HistoryView::Attempted => "History",
        HistoryView::Errors => "Job failures",
    };
    let search_label = format!("{label} search");
    let filter_label = format!("{label} state");
    let page_size_label = format!("{label} page size");
    html! {
        <section class={PanelStyle::Standard.class()}>
            <form class="flex flex-wrap items-center gap-2" onsubmit={submit}>
                <TextField class={FIELD} label={search_label} placeholder="Headword or entry:ID"
                    value={(*query).clone()} on_input={field_change(query.clone())} />
                <SelectField class={FIELD} label={filter_label} on_change={onfilter} value={(*filter).clone()}>
                    {for states.iter().map(|&(value, label)| html! {
                        <option value={value} selected={filter.as_str() == value}>{label}</option>
                    })}
                </SelectField>
                <Button class={BUTTON} kind={ButtonKind::Submit} disabled={*busy || query.trim().len() > 120}>
                    <Icon data={IconData::LUCIDE_SEARCH} width="16" height="16" />{"Search / refresh"}
                </Button>
            </form>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h4 class="font-medium">{label}</h4>
                <div class="flex items-center gap-2">
                    <SelectField class={FIELD} label={page_size_label} on_change={on_page_size}
                        value={search.page_size.to_string()} disabled={*busy}>
                        {for [DEFAULT_HISTORY_PAGE_SIZE, 20, MAX_HISTORY_PAGE_SIZE].into_iter().map(|size| html! {
                            <option value={size.to_string()} selected={search.page_size == size}>{format!("{size} / page")}</option>
                        })}
                    </SelectField>
                    <PageStepper button_class={classes!(BUTTON)} on_previous={page(false)} on_next={page(true)}
                        previous_disabled={*busy || search.offset == 0}
                        next_disabled={*busy || !data.as_ref().is_some_and(|value| value.has_more)}>
                        <span class="text-xs tabular-nums text-muted">{format!("Page {}", search.offset / search.page_size + 1)}</span>
                    </PageStepper>
                </div>
            </div>
            if *busy {
                <p role="status" class="text-sm text-muted">{"Loading…"}</p>
            } else if *failed {
                <p role="status" class="text-sm text-muted">{"Could not load jobs. See Errors."}</p>
            } else if let Some(history) = &*data {
                <JobTable history={history.clone()} view={props.view} on_select={show} />
            }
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
                    <th class="p-2">{"Target"}</th><th class="p-2">{"State"}</th>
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
                        let details_label = format!("View {}", job.target);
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
                                <td class="p-2 whitespace-nowrap">{job.state.replace('_', " ")}</td>
                                <td class="p-2 text-right tabular-nums">{job.attempts}</td>
                                if show_priority { <td class="p-2 text-right tabular-nums">{job.priority}</td> }
                                if show_error {
                                    <td class="max-w-64 p-2"><p class="line-clamp-2 break-words text-xs text-danger">{job.error.as_deref().unwrap_or("—")}</p></td>
                                }
                                <td class="p-2 text-right">
                                    <Button class={BUTTON} label={details_label} title="View details" on_click={on_click}>
                                        <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16" height="16" />
                                    </Button>
                                </td>
                            </tr>
                        }
                    })}
                </tbody>
            </DataTable>
        </div>
    }
}
