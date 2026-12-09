use zipeek_ui::typography::Typography;
mod activity;
mod configuration;
mod controller;
mod history;
mod lookup_test;
mod providers;
mod queue;
mod tabs;

use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use crate::platform::{ai::use_ai_runtime, service_hooks::use_refinement_service};
use crate::shared::ui::InlineError;
use controller::{PendingCommand, WorkerCommand, use_worker_controller};
use gloo::timers::future::TimeoutFuture;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{RefinementStatus, WorkerConfig, WorkerPhase};
use zipeek_services::refinement::SourceStatus;

const BUTTON: &str = "inline-flex min-h-9 items-center justify-center gap-2 rounded-lg border border-line px-3 py-1.5 text-sm font-medium hover:bg-raised disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-accent";
const FIELD: &str = "min-h-9 rounded-lg border border-line bg-surface px-3 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent";

use tabs::{RefinementTabs, Tab};

fn field_change(value: UseStateHandle<String>) -> Callback<InputEvent> {
    Callback::from(move |event: InputEvent| {
        value.set(event.target_unchecked_into::<HtmlInputElement>().value())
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
    let snapshot = use_state(|| None::<Rc<RefinementStatus>>);
    let controller = use_worker_controller(service.clone());
    let tab = use_state_eq(|| Tab::Activity);
    let visited = use_state_eq(|| Tab::Activity.bit());
    let action_error = use_state(|| None::<String>);
    let sources = use_state(|| None::<SourceStatus>);
    let queue_poll_error = use_state(|| None::<String>);
    let source_error = use_state(|| None::<String>);
    let context_tokens = use_state_eq(|| "20000".to_owned());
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
                        Ok(value) => {
                            snapshot.set(Some(Rc::new(value)));
                            queue_poll_error.set(None);
                        }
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
        let tokens = context_tokens.clone();
        let config = config.clone();
        let ai = ai.clone();
        let error = action_error.clone();
        Callback::from(move |_: MouseEvent| {
            let Ok(context_tokens) = tokens.parse::<u32>() else {
                error.set(Some("Enter a valid context window".into()));
                return;
            };
            if !(4096..=131072).contains(&context_tokens) {
                error.set(Some(
                    "Context window must be between 4096 and 131072 tokens".into(),
                ));
                return;
            }
            error.set(None);
            tab.set(Tab::Activity);
            request.emit(WorkerCommand::Start(WorkerConfig {
                endpoint: config.url.clone(),
                model: config.model.clone(),
                key: ai.key_for_endpoint(&config.url),
                context_tokens,
            }));
        })
    };
    let stop = {
        let request = controller.request.clone();
        let tab = tab.clone();
        Callback::from(move |_: MouseEvent| {
            tab.set(Tab::Activity);
            request.emit(WorkerCommand::Stop);
        })
    };
    let status = (*snapshot).as_ref();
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
    let queue = status.and_then(|value| value.queue.as_ref());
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
        Callback::from(move |value: Tab| {
            visited.set(*visited | value.bit());
            tab.set(value);
        })
    };
    html! {
        <section data-component="dictionary-refinement" class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-3">
                    <span class="grid size-10 shrink-0 place-items-center rounded-lg border border-line text-accent"><Icon data={IconData::LUCIDE_BOOK_OPEN} width="22" height="22" /></span>
                    <div>
                        <h3 class={Typography::Heading.class()}>{"Dictionary refinement"}</h3>
                        <p class={Typography::Caption.class()}>{"Native worker · persistent dictionary"}</p>
                    </div>
                </div>
                <div class="flex items-center gap-2">
                    <span role="status" data-refinement-phase={phase_text} class="inline-flex items-center gap-2 rounded-full border border-line px-3 py-1.5 text-xs font-medium">
                        <Icon data={phase_icon} width="14" height="14" class={phase_class} />
                        {phase_text}
                    </span>
                    <Button class={BUTTON} on_click={start} disabled={!can_start} title="Start worker" label="Start worker" data={DataAttributes::default().with("data-refinement-start", "")}>
                        <Icon data={IconData::LUCIDE_PLAY} width="16" height="16" />
                        {"Start"}
                    </Button>
                    <Button class={BUTTON} on_click={stop} disabled={!can_stop} title="Stop worker" label="Stop worker" data={DataAttributes::default().with("data-refinement-stop", "")}>
                        <Icon data={IconData::LUCIDE_SQUARE} width="16" height="16" />
                        {"Stop"}
                    </Button>
                </div>
            </div>
            if let Some(error) = poll_error {
                <InlineError message="Worker status unavailable" code="REFINEMENT_STATUS" details={error.to_string()} />
            }
            if let Some(error) = &*queue_poll_error {
                <InlineError message="Queue status unavailable" code="REFINEMENT_QUEUE" details={error.to_string()} />
            }
            if let Some(error) = status.and_then(|value| value.queue_error.as_ref()) {
                <InlineError message="Queue status unavailable" code="REFINEMENT_QUEUE" details={error.to_string()} />
            }
            if let Some(notice) = queue.and_then(|value| value.notice.as_ref()) {
                <p role="status" class="rounded-lg border border-line p-3 text-sm">{notice}</p>
            }
            if let Some(error) = displayed_worker.and_then(|value| value.error.as_ref()) {
                <InlineError message="Refinement worker failed" code="REFINEMENT_WORKER" details={error.to_string()} />
            }
            if let Some(reason) = blocker.filter(|_| !active && pending.is_none()) {
                <p class="flex items-center gap-2 text-sm text-muted">
                    <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="16" height="16" />
                    {reason}
                </p>
            }
            if let Some(error) = &controller.view.command_error {
                <InlineError message="Worker command failed" code="REFINEMENT_COMMAND" details={error.to_string()} />
            }
            if let Some(error) = &*action_error {
                <InlineError message="Refinement action failed" code="REFINEMENT_ACTION" details={error.to_string()} />
            }
            <RefinementTabs selected={*tab} onselect={select_tab} />
            if *tab == Tab::Activity {
                <activity::ActivityPanel worker={displayed_worker.cloned()} pending={pending}
                    stale={poll_error.is_some()} source={live_source.cloned()} />
            }
            if *tab == Tab::Configuration {
                <configuration::ConfigurationPanel endpoint={config.url.clone()} model={config.model.clone()}
                    tokens={(*context_tokens).clone()} oninput={field_change(context_tokens.clone())}
                    disabled={active || pending.is_some() || poll_error.is_some()} />
            }
            if *visited & Tab::Providers.bit() != 0 {
                <div hidden={*tab != Tab::Providers}>
                    <providers::ProviderPanel source={live_source.cloned()} error={(*source_error).clone()} />
                </div>
            }
            if *visited & Tab::Queue.bit() != 0 {
                <div hidden={*tab != Tab::Queue}>
                    <queue::QueuePanel snapshot={(*snapshot).clone()} error={(*queue_poll_error).clone()} />
                </div>
            }
            if *visited & Tab::History.bit() != 0 {
                <div hidden={*tab != Tab::History}>
                    <history::HistoryPanel />
                </div>
            }
        </section>
    }
}
