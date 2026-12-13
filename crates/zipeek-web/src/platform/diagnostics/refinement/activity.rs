use super::{controller::PendingCommand, job_state::state_icon};
use js_sys::Date;
use wasm_bindgen::JsValue;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{WorkerPhase, WorkerStatus};
use zipeek_services::refinement::{KaikkiStatus, SourceStatus};
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::display::duration_label;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub worker: Option<WorkerStatus>,
    pub pending: Option<PendingCommand>,
    pub source: Option<SourceStatus>,
    pub stale: bool,
}

fn stage_label(stage: &str) -> String {
    match stage {
        "starting" => "Start accepted".into(),
        "running" => "Worker initialized".into(),
        "lookup_lexical_source" => "Looking up supplementary evidence".into(),
        "source_result" => "Evidence retrieved".into(),
        "source_unavailable" => "Evidence provider unavailable".into(),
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
        "recording_evidence" => "Recording evidence provenance".into(),
        "claimed" => "Job claimed".into(),
        "kaikki_prefetch" => "Retrieving local evidence".into(),
        "reasoning" => "Waiting for AI response".into(),
        "validation" => "Validating and applying changes".into(),
        "settling" => "Recording job outcome".into(),
        "retry_scheduled" => "Retry scheduled".into(),
        "stopping" => "Settling current work before shutdown".into(),
        other => other.replace('_', " "),
    }
}

fn time_label(timestamp_ms: u64) -> String {
    let date = Date::new(&JsValue::from_f64(timestamp_ms as f64));
    format!(
        "{:02}:{:02}:{:02}",
        date.get_hours(),
        date.get_minutes(),
        date.get_seconds()
    )
}

fn event_icon(stage: &str) -> IconData {
    match stage {
        "failed" | "retry_scheduled" | "index_unavailable" | "kaikki_unavailable"
        | "source_unavailable" => IconData::LUCIDE_ALERT_TRIANGLE,
        "completed" | "unchanged" | "deferred" | "blocked" | "interrupted" => state_icon(stage).0,
        "idle" => IconData::LUCIDE_CLOCK,
        "stopped" | "stopping" => IconData::LUCIDE_SQUARE,
        "index" | "initializing" | "settling" => IconData::LUCIDE_DATABASE,
        "reasoning" => IconData::LUCIDE_CPU,
        _ => IconData::LUCIDE_ACTIVITY,
    }
}

#[function_component(ActivityPanel)]
pub fn activity_panel(props: &Props) -> Html {
    let worker = props.worker.as_ref();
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
                .stage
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
    html! {
        <section class={PanelStyle::Standard.class()} data-refinement-live-session="">
            <h4 class="flex items-center gap-2 font-medium">
                <Icon data={IconData::LUCIDE_ACTIVITY} width="18" height="18" class="text-accent" />
                {"Current operation"}
            </h4>
            <div class="rounded-lg bg-raised p-3">
                <p class="font-medium" data-refinement-stage="">{description}</p>
                if let Some(progress) = index_progress {
                    <p class="mt-1 flex items-center gap-2 text-xs text-muted">
                        <Icon data={IconData::LUCIDE_DATABASE} width="14" height="14" />
                        {progress}
                    </p>
                }
                if let Some(worker) = worker {
                    if let Some(error) = &worker.error {
                        <p role="alert" class="mt-2 break-words text-sm text-danger">{error}</p>
                    }
                    if let (Some(started), Some(seconds)) = (worker.execution_started_at_ms, worker.deadline_seconds) {
                        <p class="mt-2 text-sm text-muted">{format!("AI session elapsed {} · budget {}", duration_label((Date::now() as u64).saturating_sub(started)), duration_label(u64::from(seconds) * 1000))}</p>
                    }
                    if let Some(target) = &worker.target {
                        <p class="mt-1 text-sm text-muted">{format!("{} · {}", worker.headword.as_deref().unwrap_or("Entry"), target)}</p>
                    }
                    if let Some(model) = &worker.model {
                        <p class="mt-1 flex items-center gap-2 text-xs text-muted">
                            <Icon data={IconData::LUCIDE_CPU} width="14" height="14" />
                            {model}
                            if let Some(tokens) = worker.context_tokens {
                                {format!(" · {tokens} context tokens")}
                            }
                        </p>
                    }
                    <div class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted" aria-label="Current run diagnostics">
                        <span class="inline-flex items-center gap-1.5"><Icon data={IconData::LUCIDE_WRENCH} width="14" height="14" />{format!("{} tool calls this run", worker.tool_calls)}</span>
                        if worker.failed > 0 {
                            <span class="inline-flex items-center gap-1.5"><Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="14" height="14" class="text-danger" />{format!("{} failed attempts this run", worker.failed)}</span>
                        }
                    </div>
                    if let Some(started) = worker.started_at_ms {
                        <p class="mt-1 flex flex-wrap items-center gap-2 text-xs text-muted">
                            <Icon data={IconData::LUCIDE_CLOCK} width="14" height="14" />
                            {format!("Run accepted {}", time_label(started))}
                            if let Some(ended) = worker.ended_at_ms {
                                {format!(" · Ended {} · {}", time_label(ended), duration_label(ended.saturating_sub(started)))}
                            }
                        </p>
                    }
                }
            </div>
            <h5 class="text-xs font-medium text-muted">{"Recent events"}</h5>
            <div class="max-h-80 space-y-1 overflow-auto" data-refinement-events="">
                if let Some(worker) = worker.filter(|worker| !worker.events.is_empty()) {
                    {for worker.events.iter().rev().map(|event| html! {
                        <div class="flex items-start gap-3 border-b border-line py-2">
                            <Icon data={event_icon(&event.stage)} width="16" height="16" class={if matches!(event.stage.as_str(), "failed" | "retry_scheduled") { "shrink-0 text-danger" } else { "shrink-0 text-muted" }} />
                            <div class="min-w-0 flex-1">
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <span class="text-sm font-medium">{stage_label(&event.stage)}</span>
                                    <span class="text-xs tabular-nums text-muted">{time_label(event.timestamp_ms)}</span>
                                </div>
                                if !event.detail.is_empty() {
                                    <p class="line-clamp-2 break-words text-xs text-muted" title={event.detail.clone()}>{&event.detail}</p>
                                }
                            </div>
                        </div>
                    })}
                } else {
                    <p class={Typography::BodyMuted.class()}>{"No events"}</p>
                }
            </div>
        </section>
    }
}

