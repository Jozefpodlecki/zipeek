use super::{controller::*, job_state::state_icon, summary::remaining_jobs};
use gloo::timers::callback::Interval;
use js_sys::Date;
use wasm_bindgen::JsValue;
use yew::{
    Callback, Html, MouseEvent, Properties, function_component, html, use_effect_with, use_state_eq,
};
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::*;
use zipeek_services::refinement::*;
use zipeek_ui::button::Button;
use zipeek_ui::display::duration_label;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::progress::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub worker: Option<WorkerStatus>,
    pub queue: Option<QueueStatus>,
    pub pending: Option<PendingCommand>,
    pub source: Option<SourceStatus>,
    pub stale: bool,
    pub queue_stale: bool,
    pub on_job: Callback<String>,
}

#[derive(Properties, PartialEq)]
pub struct PhaseIndicatorProps {
    pub phase: WorkerDisplayPhase,
    #[prop_or_default]
    pub compact: bool,
}

impl WorkerDisplayPhase {
    fn icon(self) -> IconData {
        match self {
            Self::Connecting
            | Self::RequestingStart
            | Self::RequestingStop
            | Self::Known(WorkerPhase::Starting | WorkerPhase::Stopping) => {
                IconData::LUCIDE_REFRESH_CW
            }
            Self::Unavailable | Self::Known(WorkerPhase::Failed) => {
                IconData::LUCIDE_ALERT_TRIANGLE
            }
            Self::Known(WorkerPhase::Running) => IconData::LUCIDE_ACTIVITY,
            Self::Known(WorkerPhase::Stopped) => IconData::LUCIDE_CIRCLE,
        }
    }

    fn icon_class(self) -> &'static str {
        match self {
            Self::Connecting
            | Self::RequestingStart
            | Self::RequestingStop
            | Self::Known(WorkerPhase::Starting | WorkerPhase::Stopping) => {
                "text-accent motion-safe:animate-spin"
            }
            Self::Unavailable | Self::Known(WorkerPhase::Failed) => "text-danger",
            Self::Known(WorkerPhase::Running | WorkerPhase::Stopped) => "text-accent",
        }
    }
}

#[function_component(PhaseIndicator)]
pub fn phase_indicator(props: &PhaseIndicatorProps) -> Html {
    let label = props.phase.label();
    html! {
        <span
            role="status"
            aria-label={props.compact.then_some(label)}
            title={label}
            data-refinement-phase={(!props.compact).then_some(label)}
            data-compact={props.compact.to_string()}
            class="inline-flex shrink-0 items-center gap-2 text-xs font-medium data-[compact=false]:rounded-full data-[compact=false]:border data-[compact=false]:border-line data-[compact=false]:px-3 data-[compact=false]:py-1.5"
        >
            <Icon
                data={props.phase.icon()}
                width="14px"
                height="14px"
                class={props.phase.icon_class()}
            />
            if !props.compact {
                {label}
            }
        </span>
    }
}

pub fn stage_label(stage: &str) -> String {
    match stage {
        "starting" => "Start accepted".into(),
        "running" => "Worker initialized".into(),
        "lookup_lexical_source" => "Looking up supplementary evidence".into(),
        "source_result" => "Evidence retrieved".into(),
        "source_unavailable" => "Evidence provider unavailable".into(),
        "category_prefetch" => "Preparing category candidates".into(),
        "search_lexical_entries" => "Searching dictionary entries".into(),
        "search_lexical_categories" => "Searching lexical categories".into(),
        "search_grammar_patterns" => "Searching grammar patterns".into(),
        "initializing" => "Preparing persistent queue".into(),
        "index" => "Preparing evidence index".into(),
        "index_unavailable" => "Evidence index unavailable".into(),
        "waiting_for_inference" => "Waiting for inference capacity".into(),
        "claiming" => "Checking queue for available work".into(),
        "idle" => "Waiting for eligible jobs".into(),
        "loading_entry" => "Loading entry and primary evidence".into(),
        "loading_difficulty" => "Loading vocabulary difficulty context".into(),
        "difficulty_assessment" => "Difficulty assessment recorded".into(),
        "recording_evidence" => "Recording evidence provenance".into(),
        "claimed" => "Job claimed".into(),
        "kaikki_prefetch" => "Retrieving local evidence".into(),
        "reasoning" => "Waiting for AI response".into(),
        "constructing_request" => "Constructing inference request".into(),
        "processing_prompt" => "Awaiting first model output".into(),
        "generating_reasoning" => "Generating reasoning".into(),
        "generating_response" => "Generating response".into(),
        "validating_result" => "Validating model decision".into(),
        "persisting_refinement" => "Validating and persisting refinement".into(),
        "ai_result" => "AI assessment complete".into(),
        "failure_context" => "Attempt failure details".into(),
        "capability_paused" => "Refinement capability paused".into(),
        "source_provenance" => "Source provenance".into(),
        "unchanged" => "Completed without changes".into(),
        "kaikki_result" => "Local evidence retrieved".into(),
        "validation" => "Validating and applying changes".into(),
        "settling" => "Recording job outcome".into(),
        "retry_scheduled" => "Retry scheduled".into(),
        "stopping" => "Settling current work before shutdown".into(),
        other => other.replace('_', " "),
    }
}

pub(super) fn time_label(timestamp_ms: u64) -> String {
    let date = Date::new(&JsValue::from_f64(timestamp_ms as f64));
    format!(
        "{:02}:{:02}:{:02}",
        date.get_hours(),
        date.get_minutes(),
        date.get_seconds()
    )
}

pub fn event_icon(stage: &str) -> IconData {
    match stage {
        "failed" | "retry_scheduled" | "index_unavailable" | "kaikki_unavailable"
        | "source_unavailable" => IconData::LUCIDE_ALERT_TRIANGLE,
        "completed" | "unchanged" | "deferred" | "blocked" | "interrupted" => state_icon(stage).0,
        "idle" => IconData::LUCIDE_CLOCK,
        "stopped" | "stopping" => IconData::LUCIDE_SQUARE,
        "index" | "initializing" | "settling" => IconData::LUCIDE_DATABASE,
        "reasoning" | "ai_result" => IconData::LUCIDE_CPU,
        "category_prefetch"
        | "search_lexical_entries"
        | "search_lexical_categories"
        | "search_grammar_patterns"
        | "lookup_lexical_source" => IconData::LUCIDE_SEARCH,
        "failure_context" | "capability_paused" => IconData::LUCIDE_ALERT_TRIANGLE,
        _ => IconData::LUCIDE_ACTIVITY,
    }
}

#[function_component(ActivityPanel)]
pub fn activity_panel(props: &Props) -> Html {
    let worker = props.worker.as_ref();
    let clock = use_state_eq(|| Date::now() as u64);
    {
        let clock = clock.clone();
        use_effect_with(
            worker.is_some_and(|worker| {
                matches!(
                    worker.phase,
                    WorkerPhase::Starting | WorkerPhase::Running | WorkerPhase::Stopping
                )
            }) && !props.stale,
            move |running| {
                clock.set(Date::now() as u64);
                let interval =
                    (*running).then(|| Interval::new(1000, move || clock.set(Date::now() as u64)));
                move || drop(interval)
            },
        );
    }
    let description = match (props.pending, props.stale, worker) {
        (Some(PendingCommand::Start), _, _) => "Starting".into(),
        (Some(PendingCommand::Stop), _, _) => "Stopping".into(),
        (_, true, _) => "Status unavailable".into(),
        (_, _, None) => "Connecting…".into(),
        (_, _, Some(worker)) => match worker.phase {
            WorkerPhase::Stopped => "Stopped".into(),
            WorkerPhase::Failed => "Failed · see Errors".into(),
            WorkerPhase::Stopping => "Stopping".into(),
            _ => worker
                .execution_phase
                .as_deref()
                .map(stage_label)
                .unwrap_or_else(|| "Waiting for activity".into()),
        },
    };
    let index_progress = props
        .source
        .as_ref()
        .and_then(|source| match &source.kaikki {
            KaikkiStatus::Indexing {
                bytes_indexed,
                source_bytes,
            } => Some(match source_bytes.filter(|value| *value > 0) {
                Some(total) => format!(
                    "Local evidence index: {:.1}%",
                    (100.0 * *bytes_indexed as f64 / total as f64).min(100.0)
                ),
                None => format!("Local evidence index: {} bytes processed", bytes_indexed),
            }),
            _ => None,
        });
    let elapsed = worker.and_then(|worker| {
        worker.started_at_ms.map(|started| {
            worker.ended_at_ms.unwrap_or(*clock).saturating_sub(started)
        })
    });
    let throughput = worker.zip(elapsed).and_then(|(worker, elapsed)| {
        (elapsed > 0).then(|| worker.completed as f64 * 60000.0 / elapsed as f64)
    });
    let remaining = props
        .queue
        .as_ref()
        .filter(|queue| queue.available && queue.initialized && !props.queue_stale)
        .and_then(|queue| {
            let runs = &worker?.capability_runs;
            let [run] = runs.as_slice() else { return None; };
            if run.paused_reason.is_some() { return None; }
            remaining_jobs(queue, run.capability)
        });
    let estimated_remaining = worker
        .zip(elapsed)
        .zip(remaining)
        .and_then(|((worker, elapsed), remaining)| {
            (!props.stale
                && matches!(worker.phase, WorkerPhase::Running)
                && worker.completed > 0
                && elapsed > 0)
                .then(|| {
                    let estimate = remaining as f64 * elapsed as f64 / worker.completed as f64;
                    duration_label(estimate.min(u64::MAX as f64) as u64)
                })
        });
    html! {
        <section
            class={PanelStyle::Standard.class()}
            data-refinement-live-session=""
        >

            <div class="space-y-2">
                <p
                    class="font-medium"
                    data-refinement-stage=""
                >{description}</p>
                if let Some(progress) = index_progress {
                    <p class="mt-1 flex items-center gap-2 text-xs text-muted">
                        <Icon
                            data={IconData::LUCIDE_DATABASE}
                            width="14"
                            height="14"
                        />
                        {progress}
                    </p>
                }
                if let Some(worker) = worker {
                    if let Some(stage) = worker.capability.or_else(|| worker.capability_runs.first().filter(|_| worker.capability_runs.len() == 1).map(|run| run.capability)) {
                        <p
                            class="text-xs text-muted"
                            data-refinement-capability=""
                        >
                            {stage.label()}
                        </p>
                    }
                    if worker.capability_runs.len() > 1 {
                        <div
                            class="grid gap-1 sm:grid-cols-2"
                            aria-label="Refinement capability results"
                        >
                            {for worker.capability_runs.iter().map(|run| html! {
                                <div class="min-w-0 rounded-lg border border-line p-2">
                                    <p class="text-xs font-medium">
                                        {run.capability.label()}
                                    </p>
                                    <p class="text-xs text-muted tabular-nums">
                                        {format!("{} completed · {} deferred · {} failed attempts", run.completed, run.deferred, run.failed)}
                                    </p>
                                    if let Some(reason) = &run.paused_reason {
                                        <p class="mt-1 break-words text-xs text-warning">
                                            {reason}
                                        </p>
                                    }
                                </div>
                            })}
                        </div>
                    }
                    if let Some(error) = &worker.error {
                        <p
                            role="alert"
                            class="mt-2 break-words text-sm text-danger"
                        >
                            {error}
                        </p>
                    }
                    if let (Some(word), Some(target)) = (&worker.headword, &worker.target) {
                        <Button
                            class="flex w-fit items-center gap-2 text-xl font-semibold hover:text-accent"
                            title="Open current job details"
                            label="Open current job details"
                            on_click={{
                            let on_job = props.on_job.clone();
                            let target = target.clone();
                            Callback::from(move |_: MouseEvent| on_job.emit(target.clone()))
                        }}
                        >
                            {word}<Icon data={IconData::LUCIDE_INFO} width="18" height="18" class="text-muted" />
                        </Button>
                    }
                    <dl class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                        if let Some(attempt) = worker.attempt {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Current attempt"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {attempt}
                                </dd>
                            </div>
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Attempt tool calls"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {worker.attempt_tool_calls}
                                </dd>
                            </div>
                        }
                        if let Some(started) = worker.attempt_started_at_ms {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Attempt elapsed"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {duration_label((*clock).saturating_sub(started))}
                                </dd>
                            </div>
                        }
                        if let Some(started) = worker.execution_phase_started_at_ms.filter(|_| worker.ended_at_ms.is_none()) {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Operation elapsed"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {duration_label((*clock).saturating_sub(started))}
                                </dd>
                            </div>
                        }
                        if worker.inference_turn > 0 {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Inference turn"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {worker.inference_turn}
                                </dd>
                            </div>
                        }
                        if let Some(elapsed) = worker.time_to_first_visible_output_ms {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"First visible output"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {duration_label(elapsed)}
                                </dd>
                            </div>
                        }
                    </dl>
                    <dl class="grid grid-cols-2 gap-2 border-t border-line pt-2 sm:grid-cols-3">
                        <div>
                            <dt class="text-xs text-muted">{"Completed this run"}</dt>
                            <dd class="text-lg font-semibold tabular-nums">
                                {worker.completed}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs text-muted">{"Deferred this run"}</dt>
                            <dd class="text-lg font-semibold tabular-nums">
                                {worker.deferred}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs text-muted">
                                {"Failed attempts this run"}
                            </dt>
                            <dd class="text-lg font-semibold tabular-nums">
                                {worker.failed}
                            </dd>
                        </div>
                        if let Some(elapsed) = elapsed {
                            <div>
                                <dt class="text-xs text-muted">{"Run elapsed"}</dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {duration_label(elapsed)}
                                </dd>
                            </div>
                        }
                        if let Some(rate) = throughput {
                            <div>
                                <dt class="text-xs text-muted">
                                    {"Completed/min this run"}
                                </dt>
                                <dd class="text-lg font-semibold tabular-nums">
                                    {format!("{rate:.2}")}
                                </dd>
                            </div>
                        }
                    </dl>
                    if let (Some(started), Some(seconds)) = (worker.execution_started_at_ms, worker.deadline_seconds) {
                        <SessionBudget
                            elapsed={(*clock).saturating_sub(started)}
                            budget={u64::from(seconds) * 1000}
                        />
                    }
                    if let Some(model) = &worker.model {
                        <p class="mt-1 flex min-w-0 items-start gap-2 text-xs text-muted">
                            <Icon
                                data={IconData::LUCIDE_CPU}
                                width="14"
                                height="14"
                                class="shrink-0"
                            />
                            <span class="min-w-0 break-words">
                                {model}
                                if let Some(tokens) = worker.context_tokens {
                                    {format!(" · {tokens} context tokens")}
                                }
                            </span>
                        </p>
                    }
                    <div
                        class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted"
                        aria-label="Current run diagnostics"
                    >
                        if let Some(remaining) = estimated_remaining {
                            <span>
                                {format!("Estimated remaining: {remaining} at this run's rate")}
                            </span>
                        }
                        <span class="inline-flex items-center gap-1.5">
                            <Icon
                                data={IconData::LUCIDE_WRENCH}
                                width="14"
                                height="14"
                            />
                            {format!("{} tool calls this run", worker.tool_calls)}
                        </span>
                    </div>
                    if let Some(started) = worker.started_at_ms {
                        <p class="mt-1 flex flex-wrap items-center gap-2 text-xs text-muted">
                            <Icon
                                data={IconData::LUCIDE_CLOCK}
                                width="14"
                                height="14"
                            />
                            {format!("Run accepted {}", time_label(started))}
                            if let Some(ended) = worker.ended_at_ms {
                                {format!(" · Ended {}", time_label(ended))}
                            }
                        </p>
                    }
                }
            </div>

        </section>
    }
}

#[derive(Properties, PartialEq)]
struct SessionBudgetProps {
    elapsed: u64,
    budget: u64,
}

#[function_component(SessionBudget)]
fn session_budget(props: &SessionBudgetProps) -> Html {
    let elapsed = props.elapsed;
    let budget = props.budget;
    let maximum = budget.max(1);
    let fraction = (elapsed as f64 / maximum as f64).min(1.0);
    html! {
        <div class="space-y-1">
            <p class="text-sm text-muted">
                {format!("AI session {} / {}", duration_label(elapsed), duration_label(budget))}
            </p>
            <LinearProgress
                class="h-1.5 overflow-hidden rounded-full bg-raised"
                label="AI session budget used"
                value={elapsed.min(budget).to_string()}
                maximum={maximum.to_string()}
            >
                <ScaledProgressFill
                    class="h-full w-full origin-left rounded-full bg-accent"
                    {fraction}
                />
            </LinearProgress>
        </div>
    }
}
