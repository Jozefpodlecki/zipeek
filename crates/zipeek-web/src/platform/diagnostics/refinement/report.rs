use super::{activity::*, controller::WorkerView, errors::DiagnosticIssue, events::EventsPanel, job_details::JobDetails, summary::*};
use crate::shared::ui::*;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_db::refinement::*;
use zipeek_services::refinement::SourceStatus;
use zipeek_ui::{attributes::DataAttributes, button::IconButton, navigation::*};

#[derive(Clone, PartialEq, Eq)]
enum ReportSection {
    Overview,
    Events,
    Job(String),
}

impl ReportSection {
    const fn name(&self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Events => "events",
            Self::Job(_) => "job",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct RefinementExecutionReportProps {
    pub view: WorkerView,
    pub queue: Option<QueueStatus>,
    pub queue_stale: bool,
    pub source: Option<SourceStatus>,
    pub on_stop: Callback<MouseEvent>,
    pub on_close: Callback<()>,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(RefinementExecutionReport)]
pub fn refinement_execution_report(props: &RefinementExecutionReportProps) -> Html {
    let section = use_state_eq(|| ReportSection::Overview);
    let on_job = {
        let section = section.clone();
        Callback::from(move |target: String| section.set(ReportSection::Job(target)))
    };
    let on_back = {
        let section = section.clone();
        Callback::from(move |()| section.set(ReportSection::Overview))
    };
    let phase = props.view.display_phase();
    let worker = props.view.displayed_status().cloned();
    let stale = props.view.poll_error.is_some();
    let current_target = worker.as_ref().and_then(|worker| worker.target.clone());
    let mut job_option = NavigationOption::new("job", "Current job");
    job_option.disabled = current_target.is_none() && !matches!(&*section, ReportSection::Job(_));
    let options = vec![
        NavigationOption::new("overview", "Overview"),
        NavigationOption::new("events", "Events"),
        job_option,
    ];
    let header_actions = html! {
        <IconButton
            icon={IconData::LUCIDE_SQUARE}
            label="Stop refinement"
            title="Stop refinement"
            class="grid size-10 max-sm:size-12 place-items-center rounded-md text-danger hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
            width="17px"
            height="17px"
            disabled={!props.view.can_stop()}
            on_click={props.on_stop.clone()}
            data={DataAttributes::default().with("data-refinement-report-stop", "")}
        />
    };
    let title_suffix = html! {
        <PhaseIndicator
            {phase}
            compact={true}
        />
    };
    let content = match &*section {
        ReportSection::Overview => html! {
            <>
                <QueueSummary
                    queue={props.queue.clone()}
                    stale={props.queue_stale}
                    layout={QueueSummaryLayout::Report}
                />
                if let Some(source) = &props.source {
                    <p
                        class="text-xs text-muted"
                        data-refinement-provider-counts=""
                    >
                        {format!("Provider service snapshot: {} local index lookups · {} Taiwan Mandarin HTTP requests · {} Shufa HTTP requests. Counts cover the service lifetime; cache hits and disabled-provider attempts do not add requests.",source.local_lookup_count,source.taiwan_request_count,source.shufa_request_count)}
                    </p>
                }
                <ActivityPanel
                    worker={worker.clone()}
                    queue={props.queue.clone()}
                    pending={props.view.pending}
                    source={props.source.clone()}
                    {stale}
                    queue_stale={props.queue_stale}
                    {on_job}
                />

            </>
        },
        ReportSection::Events => html! { <EventsPanel {worker} {stale} /> },
        ReportSection::Job(target) => html! {
            <JobDetails
                key={target.clone()}
                target={target.clone()}
                view={HistoryView::Attempted}
                on_close={on_back}
                on_error={props.on_error.clone()}
                scroll_page={false}
            />
        },
    };
    html! {
        <Drawer
            title="Dictionary refinement"
            width={DrawerWidth::Standard}
            scroll={DrawerScroll::Content}
            {title_suffix}
            {header_actions}
            on_close={props.on_close.clone()}
        >
            <div
                data-refinement-report=""
                data-refinement-report-phase={phase.label()}
                class="flex min-h-0 min-w-0 flex-1 flex-col"
            >
                <div class="shrink-0 border-b border-line px-3 py-2">
                    <SegmentedControl
                        label="Execution report views"
                        style={NavigationStyle::Outline}
                        {options}
                        value={section.name()}
                        on_change={{
                            let section = section.clone();
                            let target = current_target;
                            Callback::from(move |value: AttrValue| match value.as_str() {
                                "overview" => section.set(ReportSection::Overview),
                                "events" => section.set(ReportSection::Events),
                                "job" if !matches!(&*section, ReportSection::Job(_)) => {
                                    if let Some(target) = &target {
                                        section.set(ReportSection::Job(target.clone()));
                                    }
                                }
                                _ => (),
                            })
                        }}
                    />
                </div>
                <div
                    key={section.name()}
                    data-refinement-report-view={section.name()}
                    class="min-h-0 min-w-0 flex-1 space-y-3 overflow-y-auto overscroll-contain p-3 sm:p-4"
                >
                    if let Some(error) = &props.view.command_error {
                        <p
                            role="alert"
                            class="break-words text-sm text-danger"
                        >
                            {format!("Worker command failed: {error}")}
                        </p>
                    }
                    if let Some(error) = &props.view.poll_error {
                        <p
                            role="status"
                            class="break-words text-sm text-warning"
                        >
                            {format!("Worker status unavailable: {error}")}
                        </p>
                    }
                    {content}
                </div>
            </div>
        </Drawer>
    }
}
