use zipeek_plugin_web::contexts::notifications::use_notification_service;
use super::capability_select::CapabilitySelect;
use std::{cell::Cell, rc::Rc};

use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::*;
use zipeek_ui::button::*;
use zipeek_ui::display::DataTable;
use zipeek_ui::input::*;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::navigation::PageStepper;

use super::{pagination::*, FIELD, ICON_BUTTON, errors::DiagnosticIssue, field_change, job_details::JobDetails, job_state::*};
use crate::{
    platform::{browser::use_clipboard, service_hooks::use_refinement_service},
};

#[derive(Clone, PartialEq, Eq)]
struct Search {
    query: String,
    state: String,
    capability: Option<RefinementCapability>,
    offset: u32,
    page_size: u32,
    revision: u32,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            query: String::new(),
            state: String::new(),
            capability: None,
            offset: 0,
            page_size: DEFAULT_PAGE_SIZE,
            revision: 0,
        }
    }
}

impl Search {
    fn request(&self, view: HistoryView) -> HistoryRequest {
        HistoryRequest {
            capability: self.capability,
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
        Callback::from(move |value: AttrValue| {
            search.set(Search {
                state: value.to_string(),
                offset: 0,
                ..(*search).clone()
            });
        })
    };
    let on_capability = {
        let search = search.clone();
        Callback::from(move |capability: Option<RefinementCapability>| {
            search.set(Search {
                capability,
                offset: 0,
                ..(*search).clone()
            });
        })
    };
    let on_page_size = {
        let search = search.clone();
        Callback::from(move |page_size: u32| {
            search.set(Search {
                page_size,
                offset: 0,
                ..(*search).clone()
            });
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
    let state_options = states.iter().map(|&value| {
        let label = if value.is_empty() { "All states" } else { state_label(value) };
        SelectOption::new(value, label)
    }).collect::<Vec<_>>();
    html! {
        <section
            class={PanelStyle::Standard.class()}
            aria-label={label}
        >
            <div
                hidden={selected.is_some()}
                class="space-y-3"
            >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <form
                    class="flex min-w-0 flex-wrap items-center gap-2"
                    onsubmit={submit}
                >
                    <TextField
                        class={FIELD}
                        label={search_label}
                        placeholder="Headword or entry:ID"
                        value={(*query).clone()}
                        on_input={field_change(query.clone())}
                    />
                    <SelectField
                        class={FIELD}
                        label={filter_label}
                        on_change={onfilter}
                        value={search.state.clone()}
                        options={state_options}
                    />
                    <CapabilitySelect
                        value={search.capability}
                        on_change={on_capability}
                    />
                    <Button
                        class={ICON_BUTTON}
                        kind={ButtonKind::Submit}
                        label="Search or refresh jobs"
                        title="Search or refresh jobs"
                        disabled={*busy || query.trim().len() > 120}
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="16"
                            height="16"
                        />
                    </Button>
                </form>
                <nav
                    class="flex items-center gap-1.5"
                    aria-label="Job pagination"
                >
                    <PageSize
                        value={search.page_size}
                        on_change={on_page_size}
                        disabled={*busy}
                    />
                    <IconButton
                        class={ICON_BUTTON}
                        icon={IconData::LUCIDE_CHEVRONS_LEFT}
                        label="First page"
                        title="First page"
                        disabled={*busy || search.offset == 0}
                        on_click={first_page}
                    />
                    <PageStepper
                        button_class={classes!(ICON_BUTTON)}
                        on_previous={page(false)}
                        on_next={page(true)}
                        previous_disabled={*busy || search.offset == 0}
                        next_disabled={*busy || !data.as_ref().is_some_and(|value| value.has_more)}
                    >
                        <span
                            class="min-w-8 text-center text-xs tabular-nums text-muted"
                            aria-live="polite"
                            title={format!("Page {}", search.offset / search.page_size + 1)}
                        >
                            <span class="sr-only">
                                {"Page "}
                            </span>
                            {search.offset / search.page_size + 1}
                        </span>
                    </PageStepper>
                </nav>
            </div>
            if *busy {
                <p
                    role="status"
                    class="text-sm text-muted"
                >{"Loading…"}</p>
            }
            if let Some(error) = &*failed {
                <div
                    role="status"
                    class="space-y-1 rounded-lg border border-line p-2 text-sm"
                >
                    <p class="font-medium text-warning">
                        {if data.is_some() { "Refresh failed · showing last results" } else { "Could not load jobs" }}
                    </p>
                    <p class="break-words text-xs text-muted">{error}</p>
                </div>
            }
            if !*busy {
                if let Some(history) = &*data {
                    <JobTable
                        history={history.clone()}
                        view={props.view}
                        on_select={show}
                    />
                }
            }
            </div>
            if props.active {
                if let Some(target) = &*selected {
                    <JobDetails
                        key={target.clone()}
                        target={target.clone()}
                        view={props.view}
                        on_close={close}
                        on_error={props.on_error.clone()}
                    />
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

#[derive(Properties, PartialEq)]
struct CopyTargetProps {
    value: String,
}

#[function_component(CopyTarget)]
fn copy_target(props: &CopyTargetProps) -> Html {
    let clipboard = use_clipboard();
    let notifications = use_notification_service();
    let value = props.value.clone();
    let label = format!("Copy {value}");
    let on_click = Callback::from(move |_: MouseEvent| {
        let clipboard = clipboard.clone();
        let notifications = notifications.clone();
        let value = value.clone();
        spawn_local(async move {
            match clipboard.write_nonempty_text(&value).await {
                Ok(()) => notifications.success("Copied to clipboard"),
                Err(_) => notifications.error("Could not copy to clipboard"),
            }
        });
    });
    html! {
        <IconButton
            class={ICON_BUTTON}
            icon={IconData::LUCIDE_COPY}
            label={label.clone()}
            title={label}
            {on_click}
        />
    }
}

fn outcome_label(job: &HistoryJob) -> String {
    match job.state.as_str() {
        "completed" if job.active_changes > 0 => job.summary.as_ref().map_or_else(
            || "Dictionary updated".into(),
            change_summary_label,
        ),
        "completed" if job.committed_changes > 0 => "Changes reverted".into(),
        "completed" if job.outcome == Some(zipeek_db::refinement::RefinementOutcome::Unchanged) => {
            "Unchanged".into()
        }
        "completed" => "No recorded changes".into(),
        "deferred" => "Deferred".into(),
        "failed" => "Failed".into(),
        "blocked" => "Blocked".into(),
        "cancelled" => "Cancelled".into(),
        "retry_scheduled" => "Retry scheduled".into(),
        _ => "—".into(),
    }
}

fn change_summary_label(summary: &zipeek_db::refinement::ChangeSummary) -> String {
    let fields = [
        (summary.senses_added, "Sense added", "senses added"),
        (summary.definitions_updated, "Definition updated", "definitions updated"),
        (summary.glosses_updated, "Glosses updated", "gloss sets updated"),
        (summary.parts_of_speech_updated, "POS updated", "POS sets updated"),
        (summary.categories_added, "Category added", "categories added"),
        (summary.categories_removed, "Category removed", "categories removed"),
        (summary.qualifiers_updated, "Qualifiers updated", "qualifier sets updated"),
        (summary.regions_updated, "Regions updated", "region sets updated"),
        (summary.usage_notes_updated, "Usage note updated", "usage notes updated"),
        (u32::from(summary.classification_updated), "Classification updated", "classification updates"),
    ];
    let mut descriptions = fields.into_iter().filter_map(|(count, singular, plural)| {
        match count {
            0 => None,
            1 => Some(singular.to_owned()),
            _ => Some(format!("{count} {plural}")),
        }
    });
    let Some(first) = descriptions.next() else {
        return "Dictionary updated".into();
    };
    let remaining = descriptions.count();
    if remaining == 0 {
        first
    } else {
        format!("{first} +{remaining} types")
    }
}

#[function_component(JobTable)]
fn job_table(props: &JobTableProps) -> Html {
    let show_error = props.view == HistoryView::Errors;
    let show_outcome = props.view == HistoryView::Attempted;
    let show_priority = props.view == HistoryView::Queue;
    if props.history.jobs.is_empty() {
        return html! { <p class="py-3 text-sm text-muted">{"No matching jobs"}</p> };
    }
    html! {
        <div class="max-h-[55dvh] overflow-auto overscroll-contain">
            <DataTable class="w-full text-left text-sm">
                <thead class="sticky top-0 z-10 bg-surface"><tr class="border-b border-line">
                    <th class="px-2 py-1">
                        {"Target"}
                    </th>
                    <th class="w-16 p-2 text-center">
                        {"State"}
                    </th>
                    if show_outcome { <th class="px-2 py-1">{"Outcome"}</th> }
                    <th class="px-2 py-1 text-right">{"Attempts"}</th>
                    if show_priority { <th class="px-2 py-1 text-right">{"Priority"}</th> }
                    if show_error { <th class="px-2 py-1">{"Error"}</th> }
                    <th class="px-2 py-1"><span class="sr-only">{"Details"}</span></th>
                </tr></thead>
                <tbody>
                    {for props.history.jobs.iter().map(|job| {
                        let target = job.target.clone();
                        let select = props.on_select.clone();
                        let on_click = Callback::from(move |_: MouseEvent| select.emit(target.clone()));
                        let copy_value = job.simplified.clone().unwrap_or_else(|| job.target.clone());
                        let details_label = format!("View {} ({})", job.target, state_label(&job.state));
                        html! {
                            <tr
                                key={job.target.clone()}
                                class="border-b border-line align-middle"
                            >
                                <td class="px-2 py-1">
                                    if let Some(word) = &job.simplified {
                                        <span class="inline-flex flex-wrap items-baseline gap-x-2">
                                            <span class="font-medium">{word}</span>
                                            <span
                                                class="text-xs text-muted"
                                                title={job.target.clone()}
                                            >
                                                {job.target.strip_prefix("entry:").unwrap_or(&job.target)}
                                            </span>
                                        </span>
                                    } else {
                                        {&job.target}
                                    }
                                </td>
                                <td class="px-2 py-1 text-center">
                                    <JobStateIndicator state={job.state.clone()} />
                                </td>
                                if show_outcome {
                                    <td class="px-2 py-1 text-xs">
                                        {outcome_label(job)}
                                    </td>
                                }
                                <td class="px-2 py-1 text-right tabular-nums">
                                    {job.attempts}
                                </td>
                                if show_priority { <td class="px-2 py-1 text-right tabular-nums">{job.priority}</td> }
                                if show_error {
                                    <td class="max-w-64 p-2">
                                        <p class="line-clamp-2 break-words text-xs text-danger">
                                            {job.error.as_deref().unwrap_or("—")}
                                        </p>
                                    </td>
                                }
                                <td class="px-2 py-1 text-right">
                                    <div class="inline-flex items-center gap-1">
                                        <CopyTarget value={copy_value} />
                                        <IconButton
                                            class={ICON_BUTTON}
                                            label={details_label.clone()}
                                            title={details_label}
                                            {on_click}
                                            icon={IconData::LUCIDE_INFO}
                                        />
                                    </div>
                                </td>
                            </tr>
                        }
                    })}
                </tbody>
            </DataTable>
        </div>
    }
}
