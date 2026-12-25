mod activity;
mod capability_select;
mod configuration;
mod run_configuration;
mod controller;
mod errors;
mod events;
mod history;
mod job_details;
mod job_state;
mod lookup_test;
mod providers;
mod remote_controls;
mod provider;
mod snapshots;
mod widget;
pub use provider::RefinementTaskProvider;
mod pagination;
mod diagnostic_info;
mod difficulty_details;
mod queue;
mod report;
mod summary;
mod tabs;

use crate::platform::ai::use_ai_runtime;
use errors::DiagnosticIssue;
use provider::use_refinement_task;
use run_configuration::{RunConfiguration, RunConfigurationAction};
use web_sys::{HtmlElement, HtmlInputElement};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::*;
use zipeek_services::refinement::KaikkiStatus;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

use activity::{ActivityPanel, PhaseIndicator};
use summary::*;
use tabs::{RefinementTabs, Tab};

const BUTTON: &str = "inline-flex min-h-9 items-center justify-center gap-2 rounded-lg border border-line px-3 py-1.5 text-sm font-medium hover:bg-raised disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-accent";
const ICON_BUTTON: &str = ButtonVariant::CompactIconOutline.class();
const FIELD: &str = "min-h-9 rounded-lg border border-line bg-surface px-3 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent";

fn field_change(value: UseStateHandle<String>) -> Callback<InputEvent> {
    Callback::from(move |event: InputEvent| {
        value.set(event.target_unchecked_into::<HtmlInputElement>().value())
    })
}

#[function_component(RefinementDiagnostics)]
pub fn refinement_diagnostics() -> Html {
    let task = use_refinement_task();
    let ai = use_ai_runtime();
    let config = ai.configuration();
    let tab = use_state_eq(|| Tab::Activity);
    let report_trigger = use_node_ref();
    let restore_report_focus = use_mut_ref(|| false);
    {
        let task = task.clone();
        use_effect_with((), move |_| {
            task.set_page_visible(true);
            move || task.set_page_visible(false)
        });
    }
    {
        let report_trigger = report_trigger.clone();
        let restore_report_focus = restore_report_focus.clone();
        use_effect_with(task.report_open(), move |open| {
            if !*open && restore_report_focus.replace(false) {
                if let Some(button) = report_trigger.cast::<HtmlElement>() {
                    let _ = button.focus();
                }
            }
        });
    }
    let activity_target = use_state_eq(|| None::<String>);
    let visited = use_state_eq(|| Tab::Activity.bit());
    let report_error = task.error_callback();
    let clear_issue = task.clear_issue_callback();
    let run_config = use_reducer_eq(RunConfiguration::default);
    let on_capability = {
        let state = run_config.clone();
        Callback::from(move |(capability, enabled)| {
            state.dispatch(RunConfigurationAction::Capability(capability, enabled));
        })
    };
    let start = {
        let task = task.clone();
        let tab = tab.clone();
        let activity_target = activity_target.clone();
        let run_config = run_config.clone();
        let config = config.clone();
        let ai = ai.clone();
        let report_error = report_error.clone();
        Callback::from(move |_: MouseEvent| {
            let (context_tokens, deadline_seconds) = match run_config.validate() {
                Ok(values) => values,
                Err(reason) => {
                    report_error.emit(DiagnosticIssue::new(
                        "REFINEMENT_ACTION",
                        "Invalid refinement configuration",
                        reason.into(),
                    ));
                    return;
                }
            };
            activity_target.set(None);
            tab.set(Tab::Activity);
            task.start(WorkerConfig {
                enabled_capabilities: run_config.capabilities.clone(),
                endpoint: config.url.clone(),
                model: config.model.clone(),
                key: ai.key_for_endpoint(&config.url),
                context_tokens,
                deadline_seconds,
            });
        })
    };
    let stop = {
        let task = task.clone();
        let tab = tab.clone();
        let activity_target = activity_target.clone();
        Callback::from(move |_: MouseEvent| {
            activity_target.set(None);
            tab.set(Tab::Activity);
            task.stop();
        })
    };
    let open_report = {
        let task = task.clone();
        let restore_report_focus = restore_report_focus.clone();
        Callback::from(move |_: MouseEvent| {
            *restore_report_focus.borrow_mut() = true;
            task.open_report();
        })
    };
    let view = task.view();
    let pending = view.pending;
    let worker = view.status.as_ref();
    let displayed_worker = view.displayed_status();
    let poll_error = view.poll_error.as_ref();
    let active = view.active();
    let phase = view.display_phase();
    let snapshot = task.queue();
    let queue_poll_error = task.queue_error();
    let source_error = task.source_error();
    let available = queue_poll_error.is_none() && snapshot.is_some_and(|value| value.available);
    let live_source = task.source().filter(|_| source_error.is_none());
    let blocker = if poll_error.is_some() {
        Some("Cannot verify worker status. Waiting for reconnection.")
    } else if worker.is_none() {
        Some("Waiting for native worker status.")
    } else if queue_poll_error.is_some() {
        Some("Cannot verify dictionary availability.")
    } else if snapshot.is_none() {
        Some("Checking dictionary availability.")
    } else if !available {
        Some("The development dictionary is not available.")
    } else if config.model.trim().is_empty() {
        Some("Select an AI model in Settings before starting.")
    } else if config.model.len() > 256 {
        Some("The configured AI model name exceeds 256 bytes.")
    } else if config.url.trim().is_empty() {
        Some("Configure an AI endpoint in Settings before starting.")
    } else {
        run_config.validate().err()
    };
    let can_start = !active && pending.is_none() && blocker.is_none();
    let can_stop = view.can_stop();
    let select_tab = {
        let tab = tab.clone();
        let visited = visited.clone();
        let activity_target = activity_target.clone();
        Callback::from(move |value: Tab| {
            if value == Tab::Activity {
                activity_target.set(None);
            }
            visited.set(*visited | value.bit());
            tab.set(value);
        })
    };
    let kaikki_error = live_source.and_then(|value| match &value.kaikki {
        KaikkiStatus::Failed { error } => Some(error),
        _ => None,
    });
    let mut issues = Vec::new();
    for (code, title, detail) in [
        (
            "REFINEMENT_WORKER",
            "Refinement worker failed",
            displayed_worker.and_then(|value| value.error.as_ref()),
        ),
        ("REFINEMENT_STATUS", "Worker status unavailable", poll_error),
        (
            "REFINEMENT_COMMAND",
            "Worker command failed",
            view.command_error.as_ref(),
        ),
        (
            "REFINEMENT_QUEUE",
            "Queue status unavailable",
            queue_poll_error,
        ),
        (
            "REFINEMENT_SOURCES",
            "Provider status unavailable",
            source_error,
        ),
        (
            "REFINEMENT_KAIKKI",
            "Kaikki index unavailable",
            kaikki_error,
        ),
    ] {
        if let Some(detail) = detail {
            issues.push(DiagnosticIssue::new(code, title, detail.clone()));
        }
    }
    issues.extend(task.issues().iter().cloned());
    let has_errors = !issues.is_empty() || worker.is_some_and(|value| value.failed > 0);
    let start_title = blocker.unwrap_or("Start worker");
    html! {
        <section
            data-component="dictionary-refinement"
            class="space-y-3"
        >
            <div class="flex flex-wrap items-start justify-between gap-3">
                <QueueSummary
                    queue={snapshot.cloned()}
                    stale={queue_poll_error.is_some()}
                    layout={QueueSummaryLayout::Header}
                />
                <div class="flex max-w-full flex-wrap items-center gap-2">
                    <PhaseIndicator {phase} />
                    <IconButton
                        icon={IconData::LUCIDE_FILE_TEXT}
                        class="grid size-9 max-sm:size-12 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        label="View refinement execution report"
                        title="View refinement execution report"
                        on_click={open_report}
                        node_ref={report_trigger}
                        data={DataAttributes::default().with("data-refinement-report-open", "")}
                    />
                    <Button
                        class={BUTTON}
                        on_click={start}
                        disabled={!can_start}
                        title={start_title}
                        label="Start worker"
                        data={DataAttributes::default().with("data-refinement-start", "")}
                    >
                        <Icon
                            data={IconData::LUCIDE_PLAY}
                            width="16"
                            height="16"
                        />
                        {"Start"}
                    </Button>
                    <Button
                        class={BUTTON}
                        on_click={stop.clone()}
                        disabled={!can_stop}
                        title="Stop worker"
                        label="Stop worker"
                        data={DataAttributes::default().with("data-refinement-stop", "")}
                    >
                        <Icon
                            data={IconData::LUCIDE_SQUARE}
                            width="16"
                            height="16"
                        />
                        {"Stop"}
                    </Button>
                </div>
            </div>
            <RefinementTabs
                selected={*tab}
                onselect={select_tab.clone()}
                {has_errors}
            />
            if *tab == Tab::Activity {
                if let Some(error) = &view.command_error {
                    <p
                        role="alert"
                        class="break-words text-sm text-danger"
                    >
                        {format!("Worker command failed: {error}")}
                    </p>
                }
                if let Some(error) = poll_error {
                    <p
                        role="status"
                        class="break-words text-sm text-warning"
                    >
                        {format!("Worker status unavailable: {error}")}
                    </p>
                }
                if let Some(target) = &*activity_target {
                    <job_details::JobDetails
                        key={target.clone()}
                        target={target.clone()}
                        view={HistoryView::Attempted}
                        on_close={{ let activity_target = activity_target.clone(); Callback::from(move |_: ()| activity_target.set(None)) }}
                        on_error={report_error.clone()}
                    />
                } else {
                    <ActivityPanel
                        worker={displayed_worker.cloned()}
                        queue={snapshot.cloned()}
                        {pending}
                        stale={poll_error.is_some()}
                        queue_stale={queue_poll_error.is_some()}
                        source={live_source.cloned()}
                        on_job={{
                            let activity_target = activity_target.clone();
                            Callback::from(move |target: String| activity_target.set(Some(target)))
                        }}
                    />
                }
            }
            if *tab == Tab::Events {
                <events::EventsPanel
                    worker={displayed_worker.cloned()}
                    stale={poll_error.is_some()}
                />
            }
            if *tab == Tab::Configuration {
                <configuration::ConfigurationPanel
                    endpoint={config.url.clone()}
                    model={config.model.clone()}
                    tokens={run_config.context_tokens}
                    oninput={{
                        let state = run_config.clone();
                        Callback::from(move |value| state.dispatch(RunConfigurationAction::ContextTokens(value)))
                    }}
                    deadline={run_config.deadline_seconds}
                    on_deadline={{
                        let state = run_config.clone();
                        Callback::from(move |value| state.dispatch(RunConfigurationAction::DeadlineSeconds(value)))
                    }}
                    capabilities={run_config.capabilities.clone()}
                    on_capability={on_capability.clone()}
                    disabled={active || pending.is_some() || poll_error.is_some()}
                />
                if let Some(reason) = blocker.filter(|_| !active && pending.is_none()) {
                    <p
                        role="status"
                        class="text-sm text-muted"
                    >{reason}</p>
                }
            }
            if *visited & Tab::Providers.bit() != 0 {
                <div hidden={*tab != Tab::Providers}>
                    <providers::ProviderPanel
                        source={live_source.cloned()}
                        on_error={report_error.clone()}
                        on_clear_issue={clear_issue}
                    />
                </div>
            }
            if *visited & Tab::Queue.bit() != 0 {
                <div hidden={*tab != Tab::Queue}>
                    <queue::QueuePanel
                        available={available}
                        live={active}
                        active={*tab == Tab::Queue}
                        on_error={report_error.clone()}
                    />
                </div>
            }
            if *visited & Tab::History.bit() != 0 {
                <div hidden={*tab != Tab::History}>
                    <history::JobList
                        view={HistoryView::Attempted}
                        active={*tab == Tab::History}
                        live={active}
                        on_error={report_error.clone()}
                    />
                </div>
            }
            if *visited & Tab::Errors.bit() != 0 {
                <div hidden={*tab != Tab::Errors}>
                    <errors::ErrorsPanel
                        {issues}
                        active={*tab == Tab::Errors}
                        live={active}
                        on_error={report_error.clone()}
                    />
                </div>
            }
        </section>
    }
}
