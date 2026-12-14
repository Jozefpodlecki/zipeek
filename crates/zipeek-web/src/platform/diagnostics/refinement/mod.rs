use zipeek_ui::typography::Typography;
mod activity;
mod configuration;
mod controller;
mod errors;
mod events;
mod history;
mod job_details;
mod job_state;
mod lookup_test;
mod providers;
mod queue;
mod summary;
mod tabs;

use crate::platform::{ai::use_ai_runtime, service_hooks::use_refinement_service};
use crate::shared::notifications::use_notification_service;
use controller::{PendingCommand, WorkerCommand, use_worker_controller};
use errors::{ActionIssueUpdate, ActionIssues, DiagnosticIssue};
use gloo::timers::future::TimeoutFuture;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::{InputEvent, TargetCast};
use yew::prelude::{
    Callback, Html, MouseEvent, UseStateHandle, classes,
    function_component, html, use_effect_with, use_reducer_eq, use_state, use_state_eq,
};
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{
    DEFAULT_REFINEMENT_DEADLINE_SECONDS, HistoryView, MAX_REFINEMENT_DEADLINE_SECONDS,
    MIN_REFINEMENT_DEADLINE_SECONDS, QueueStatus, WorkerConfig, WorkerPhase,
};
use zipeek_services::refinement::{KaikkiStatus, SourceStatus};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{Button, ButtonVariant};

const BUTTON: &str = "inline-flex min-h-9 items-center justify-center gap-2 rounded-lg border border-line px-3 py-1.5 text-sm font-medium hover:bg-raised disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-accent";
const ICON_BUTTON: &str = ButtonVariant::CompactIconOutline.class();
const FIELD: &str = "min-h-9 rounded-lg border border-line bg-surface px-3 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent";

use tabs::{RefinementTabs, Tab};

fn field_change(value: UseStateHandle<String>) -> Callback<InputEvent> {
    Callback::from(move |event: InputEvent| {
        value.set(event.target_unchecked_into::<HtmlInputElement>().value())
    })
}

fn number_change(value: UseStateHandle<String>) -> Callback<Option<u32>> {
    Callback::from(move |next: Option<u32>| {
        value.set(next.map(|number| number.to_string()).unwrap_or_default())
    })
}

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
    let snapshot = use_state_eq(|| None::<QueueStatus>);
    let controller = use_worker_controller(service.clone());
    let tab = use_state_eq(|| Tab::Activity);
    let activity_target = use_state_eq(|| None::<String>);
    let visited = use_state_eq(|| Tab::Activity.bit());
    let action_issues = use_reducer_eq(ActionIssues::default);
    let notifications = use_notification_service();
    let report_error = {
        let action_issues = action_issues.clone();
        Callback::from(move |issue: DiagnosticIssue| {
            if issue.notify {
                notifications.error(issue.title);
            }
            action_issues.dispatch(ActionIssueUpdate::Record(issue));
        })
    };
    let clear_issue = {
        let action_issues = action_issues.clone();
        Callback::from(move |code: &'static str| {
            action_issues.dispatch(ActionIssueUpdate::Clear(code))
        })
    };
    let sources = use_state(|| None::<SourceStatus>);
    let queue_poll_error = use_state(|| None::<String>);
    let source_error = use_state(|| None::<String>);
    let context_tokens = use_state_eq(|| "20000".to_owned());
    let deadline_seconds = use_state_eq(|| DEFAULT_REFINEMENT_DEADLINE_SECONDS.to_string());
    {
        let service = service.clone();
        let snapshot = snapshot.clone();
        let queue_poll_error = queue_poll_error.clone();
        use_effect_with((), move |_| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            spawn_local(async move {
                while !active.get() {
                    let result = service.status().await;
                    if active.get() {
                        break;
                    }
                    match result {
                        Ok(value) => match value.queue {
                            Some(queue) => {
                                snapshot.set(Some(queue));
                                queue_poll_error.set(None);
                            }
                            None => queue_poll_error.set(Some(
                                value
                                    .queue_error
                                    .unwrap_or_else(|| "Native queue status unavailable".into()),
                            )),
                        },
                        Err(error) => queue_poll_error.set(Some(error.to_string())),
                    }
                    TimeoutFuture::new(2500).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    {
        let service = service.clone();
        let sources = sources.clone();
        let source_error = source_error.clone();
        use_effect_with((), move |_| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            spawn_local(async move {
                while !active.get() {
                    let result = service.sources().await;
                    if active.get() {
                        break;
                    }
                    match result {
                        Ok(value) => {
                            sources.set(Some(value));
                            source_error.set(None);
                        }
                        Err(error) => source_error.set(Some(error.to_string())),
                    }
                    TimeoutFuture::new(2500).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    let start = {
        let request = controller.request.clone();
        let tab = tab.clone();
        let activity_target = activity_target.clone();
        let tokens = context_tokens.clone();
        let deadline = deadline_seconds.clone();
        let config = config.clone();
        let ai = ai.clone();
        let report_error = report_error.clone();
        Callback::from(move |_: MouseEvent| {
            let Ok(context_tokens) = tokens.parse::<u32>() else {
                report_error.emit(DiagnosticIssue::new(
                    "REFINEMENT_ACTION",
                    "Invalid context window",
                    "Enter a valid context window".into(),
                ));
                return;
            };
            if !(4096..=131072).contains(&context_tokens) {
                report_error.emit(DiagnosticIssue::new(
                    "REFINEMENT_ACTION",
                    "Invalid context window",
                    "Context window must be between 4096 and 131072 tokens".into(),
                ));
                return;
            }
            let Ok(deadline_seconds) = deadline.parse::<u32>() else {
                return;
            };
            if !(MIN_REFINEMENT_DEADLINE_SECONDS..=MAX_REFINEMENT_DEADLINE_SECONDS)
                .contains(&deadline_seconds)
            {
                return;
            }
            activity_target.set(None);
            tab.set(Tab::Activity);
            request.emit(WorkerCommand::Start(WorkerConfig {
                endpoint: config.url.clone(),
                model: config.model.clone(),
                key: ai.key_for_endpoint(&config.url),
                context_tokens,
                deadline_seconds,
            }));
        })
    };
    let stop = {
        let request = controller.request.clone();
        let tab = tab.clone();
        let activity_target = activity_target.clone();
        Callback::from(move |_: MouseEvent| {
            activity_target.set(None);
            tab.set(Tab::Activity);
            request.emit(WorkerCommand::Stop);
        })
    };
    let pending = controller.view.pending;
    let worker = controller.view.status.as_ref();
    let displayed_worker = worker.filter(|_| pending != Some(PendingCommand::Start));
    let poll_error = controller.view.poll_error.as_ref();
    let phase = worker.map(|value| value.phase);
    let active = matches!(
        phase,
        Some(WorkerPhase::Running | WorkerPhase::Starting | WorkerPhase::Stopping)
    );
    let phase_text = match (pending, phase, poll_error.is_some()) {
        (Some(PendingCommand::Start), _, _) => "Requesting start",
        (Some(PendingCommand::Stop), _, _) => "Requesting stop",
        (_, _, true) => "Status unavailable",
        (_, Some(phase), false) => phase_label(phase),
        _ => "Connecting",
    };
    let phase_icon = match (pending, phase, poll_error.is_some()) {
        (Some(_), _, _) | (_, Some(WorkerPhase::Starting | WorkerPhase::Stopping), false) => {
            IconData::LUCIDE_REFRESH_CW
        }
        (_, _, true) | (_, Some(WorkerPhase::Failed), false) => IconData::LUCIDE_ALERT_TRIANGLE,
        (_, Some(WorkerPhase::Running), false) => IconData::LUCIDE_ACTIVITY,
        (_, Some(WorkerPhase::Stopped), false) => IconData::LUCIDE_CIRCLE,
        _ => IconData::LUCIDE_REFRESH_CW,
    };
    let phase_class = classes!(
        if phase_icon == IconData::LUCIDE_REFRESH_CW {
            "motion-safe:animate-spin"
        } else {
            ""
        },
        if phase_icon == IconData::LUCIDE_ALERT_TRIANGLE {
            "text-danger"
        } else {
            "text-accent"
        },
    );
    let queue = (*snapshot).as_ref();
    let available = (*queue_poll_error).is_none() && queue.is_some_and(|value| value.available);
    let source = (*sources).as_ref();
    let live_source = source.filter(|_| (*source_error).is_none());
    let blocker = if poll_error.is_some() {
        Some("Cannot verify worker status. Waiting for reconnection.")
    } else if worker.is_none() {
        Some("Waiting for native worker status.")
    } else if (*queue_poll_error).is_some() {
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
    } else if !context_tokens
        .parse::<u32>()
        .is_ok_and(|value| (4096..=131072).contains(&value))
    {
        Some("Set a context window between 4096 and 131072 tokens in Configuration.")
    } else if !deadline_seconds.parse::<u32>().is_ok_and(|value| {
        (MIN_REFINEMENT_DEADLINE_SECONDS..=MAX_REFINEMENT_DEADLINE_SECONDS).contains(&value)
    }) {
        Some("Set an AI execution deadline between 60 and 1800 seconds in Configuration.")
    } else {
        None
    };
    let can_start = !active && pending.is_none() && blocker.is_none();
    let can_stop = pending.is_none()
        && (poll_error.is_some()
            || matches!(phase, Some(WorkerPhase::Starting | WorkerPhase::Running)));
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
            controller.view.command_error.as_ref(),
        ),
        (
            "REFINEMENT_QUEUE",
            "Queue status unavailable",
            (*queue_poll_error).as_ref(),
        ),
        (
            "REFINEMENT_SOURCES",
            "Provider status unavailable",
            (*source_error).as_ref(),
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
    issues.extend(action_issues.items().iter().cloned());
    let has_errors = !issues.is_empty() || worker.is_some_and(|value| value.failed > 0);
    let start_title = blocker.unwrap_or("Start worker");
    html! {
        <section data-component="dictionary-refinement" class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-3">
                    <span class="grid size-10 shrink-0 place-items-center rounded-lg border border-line text-accent"><Icon data={IconData::LUCIDE_BOOK_OPEN} width="22" height="22" /></span>
                    <div>
                        <h3 class={Typography::Heading.class()}>{"Dictionary refinement"}</h3>
                    </div>
                </div>
                <div class="flex items-center gap-2">
                    <span role="status" data-refinement-phase={phase_text} class="inline-flex items-center gap-2 rounded-full border border-line px-3 py-1.5 text-xs font-medium">
                        <Icon data={phase_icon} width="14" height="14" class={phase_class} />
                        {phase_text}
                    </span>
                    <Button class={BUTTON} on_click={start} disabled={!can_start} title={start_title} label="Start worker" data={DataAttributes::default().with("data-refinement-start", "")}>
                        <Icon data={IconData::LUCIDE_PLAY} width="16" height="16" />
                        {"Start"}
                    </Button>
                    <Button class={BUTTON} on_click={stop} disabled={!can_stop} title="Stop worker" label="Stop worker" data={DataAttributes::default().with("data-refinement-stop", "")}>
                        <Icon data={IconData::LUCIDE_SQUARE} width="16" height="16" />
                        {"Stop"}
                    </Button>
                </div>
            </div>
            <summary::QueueSummary queue={(*snapshot).clone()} stale={queue_poll_error.is_some()} />
            <RefinementTabs selected={*tab} onselect={select_tab.clone()} {has_errors} />
            if *tab == Tab::Activity {
                if let Some(target) = &*activity_target {
                    <job_details::JobDetails key={target.clone()} target={target.clone()} view={HistoryView::Attempted}
                        on_close={{ let activity_target = activity_target.clone(); Callback::from(move |_: ()| activity_target.set(None)) }} on_error={report_error.clone()} />
                } else {
                    <activity::ActivityPanel worker={displayed_worker.cloned()} queue={(*snapshot).clone()} pending={pending}
                        stale={poll_error.is_some()} source={live_source.cloned()}
                        on_events={select_tab.reform(|_: MouseEvent| Tab::Events)}
                        on_job={{ let activity_target = activity_target.clone(); Callback::from(move |target: String| activity_target.set(Some(target))) }} />
                }
            }
            if *tab == Tab::Events {
                <events::EventsPanel worker={displayed_worker.cloned()} stale={poll_error.is_some()} />
            }
            if *tab == Tab::Configuration {
                <configuration::ConfigurationPanel endpoint={config.url.clone()} model={config.model.clone()}
                    tokens={context_tokens.parse::<u32>().ok()} oninput={number_change(context_tokens.clone())}
                    deadline={deadline_seconds.parse::<u32>().ok()} on_deadline={number_change(deadline_seconds.clone())}
                    disabled={active || pending.is_some() || poll_error.is_some()} />
                if let Some(reason) = blocker.filter(|_| !active && pending.is_none()) {
                    <p role="status" class="text-sm text-muted">{reason}</p>
                }
            }
            if *visited & Tab::Providers.bit() != 0 {
                <div hidden={*tab != Tab::Providers}>
                    <providers::ProviderPanel source={live_source.cloned()} on_error={report_error.clone()} on_clear_issue={clear_issue} />
                </div>
            }
            if *visited & Tab::Queue.bit() != 0 {
                <div hidden={*tab != Tab::Queue}>
                    <queue::QueuePanel available={available} live={active}
                        active={*tab == Tab::Queue} on_error={report_error.clone()} />
                </div>
            }
            if *visited & Tab::History.bit() != 0 {
                <div hidden={*tab != Tab::History}>
                    <history::JobList view={HistoryView::Attempted} active={*tab == Tab::History} live={active} on_error={report_error.clone()} />
                </div>
            }
            if *visited & Tab::Errors.bit() != 0 {
                <div hidden={*tab != Tab::Errors}>
                    <errors::ErrorsPanel {issues} active={*tab == Tab::Errors} live={active} on_error={report_error} />
                </div>
            }
        </section>
    }
}
