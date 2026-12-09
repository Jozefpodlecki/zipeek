use super::controller::PendingCommand;
use js_sys::Date;
use wasm_bindgen::JsValue;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{WorkerPhase, WorkerStatus};
use zipeek_services::refinement::{KaikkiStatus, SourceStatus};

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
        "completed" | "unchanged" => IconData::LUCIDE_CHECK_CIRCLE,
        "idle" | "deferred" | "interrupted" => IconData::LUCIDE_CLOCK,
        "stopped" | "stopping" => IconData::LUCIDE_SQUARE,
        "index" | "initializing" | "settling" => IconData::LUCIDE_DATABASE,
        "reasoning" => IconData::LUCIDE_CPU,
        _ => IconData::LUCIDE_ACTIVITY,
    }
}

#[function_component(LiveSession)]
pub fn live_session(props: &Props) -> Html {
    let worker = props.worker.as_ref();
    let description = match (props.pending, props.stale, worker) {
        (Some(PendingCommand::Start), _, _) => "Sending start command to native worker".into(),
        (Some(PendingCommand::Stop), _, _) => "Sending cancellation command".into(),
        (_, true, _) => "Last known activity — current status unavailable".into(),
        (_, _, None) => "Connecting to native worker".into(),
        (_, _, Some(worker)) => match worker.phase {
            WorkerPhase::Stopped => "Worker stopped. No background refinement is running.".into(),
            WorkerPhase::Failed => {
                "Worker terminated after an error. Review the failure before restarting.".into()
            }
            WorkerPhase::Stopping => "Stopping: waiting for outstanding work to settle".into(),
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
        <section class="space-y-3 rounded-xl border border-line p-4" data-refinement-live-session="">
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
                    if let Some(started) = worker.started_at_ms {
                        <p class="mt-1 flex flex-wrap items-center gap-2 text-xs text-muted">
                            <Icon data={IconData::LUCIDE_CLOCK} width="14" height="14" />
                            {format!("Run accepted {}", time_label(started))}
                            if let Some(ended) = worker.ended_at_ms {
                                {format!(" · Ended {} · {}s", time_label(ended), ended.saturating_sub(started) / 1000)}
                            }
                        </p>
                    }
                }
            </div>
            <h5 class="text-xs font-medium text-muted">{"Recent events · newest first"}</h5>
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
                                <p class="whitespace-pre-wrap break-words text-xs text-muted">{&event.detail}</p>
                            </div>
                        </div>
                    })}
                } else {
                    <p class="text-sm text-muted">{"No worker events recorded yet."}</p>
                }
            </div>
        </section>
    }
}

#[function_component(ActivityPanel)]
pub fn activity_panel(props: &Props) -> Html {
    let displayed_worker = props.worker.as_ref();
    html! {
        <div class="space-y-3">
                    <LiveSession worker={displayed_worker.cloned()} pending={props.pending}
                        stale={props.stale} source={props.source.clone()} />
                    <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                        {for [
                            (IconData::LUCIDE_CHECK_CIRCLE, "Completed", displayed_worker.map(|w| w.completed)),
                            (IconData::LUCIDE_CLOCK, "Deferred", displayed_worker.map(|w| w.deferred)),
                            (IconData::LUCIDE_ALERT_TRIANGLE, "Failed attempts", displayed_worker.map(|w| w.failed)),
                            (IconData::LUCIDE_WRENCH, "AI tool calls", displayed_worker.map(|w| w.tool_calls)),
                        ].into_iter().map(|(icon, label, count)| html! {
                            <div class="flex items-center gap-3 rounded-xl border border-line p-3">
                                <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-raised text-muted">
                                    <Icon data={icon} width="19" height="19" />
                                </span>
                                <div class="min-w-0">
                                    <p class="text-xs text-muted">{label}</p>
                                    <p class="text-xl font-semibold tabular-nums">
                                        {count.map_or_else(|| "—".into(), |value| value.to_string())}
                                    </p>
                                </div>
                            </div>
                        })}
                    </div>
        </div>
    }
}
