use crate::platform::performance_clock::use_performance_clock;
use crate::simulator::task::*;
use gloo::timers::callback::Interval;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::learning::simulation::ArrowFallbackReason;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;

use super::ReportTaskProps;

#[function_component(ExecutionTimings)]
fn execution_timings(props: &ReportTaskProps) -> Html {
    let task = &props.task;
    let clock = use_performance_clock();
    let tick = use_state_eq(|| 0_u64);
    {
        let clock = clock.clone();
        let tick = tick.clone();
        use_effect_with(task.running(), move |running| {
            let interval =
                (*running).then(|| Interval::new(1000, move || tick.set(clock.now_ms() as u64)));
            move || drop(interval)
        });
    }
    let delta = task.live_delta_ms(clock.now_ms() as u64);
    let stage_elapsed = |stage| {
        task.timings
            .iter()
            .find(|timing| timing.stage == stage)
            .map_or(0, |timing| timing.elapsed_ms)
            .saturating_add(if task.stage == stage { delta } else { 0 })
    };
    html! {
        <>
            if task.phase != TaskPhase::Idle {
                <section
                    class={PanelStyle::Compact.class()}
                    aria-label="Execution timings"
                >
                    {for task.timings.iter().map(|timing| timing.stage).filter(|stage| *stage != SimulatorStage::Complete && *stage != task.stage).map(|stage| html! {
                        <div class="flex items-center justify-between gap-2 text-sm">
                            <span>
                                {stage.label()}
                            </span>
                            <span class="tabular-nums text-muted">
                                {format!("{:.1}s", stage_elapsed(stage) as f64 / 1000.0)}
                            </span>
                        </div>
                    })}
                    if task.stage != SimulatorStage::Complete {
                        <div class="flex items-center justify-between gap-2 text-sm">
                            <span>
                                {task.stage.label()}
                            </span>
                            <span class="tabular-nums text-muted">
                                {format!("{:.1}s", stage_elapsed(task.stage) as f64 / 1000.0)}
                            </span>
                        </div>
                    }
                </section>
            }
        </>
    }
}

#[function_component(Performance)]
pub fn performance(props: &ReportTaskProps) -> Html {
    let task = &props.task;
    let responsiveness = &task.responsiveness;
    let expanded = use_state_eq(|| false);
    let toggle = {
        let expanded = expanded.clone();
        Callback::from(move |_: MouseEvent| expanded.set(!*expanded))
    };
    html! {
        <>
            <ExecutionTimings task={task.clone()} />
            if let Some(metrics) = task.worker_metrics {
                <section
                    class="rounded-lg border border-line p-3"
                    data-simulator-ingestion-summary=""
                >
                    <h4 class="mb-3 text-sm font-semibold">{"Data transport"}</h4>
                    <dl class="grid grid-cols-2 gap-2 text-sm sm:grid-cols-4">
                        {for [
                            ("Arrow transfers", metrics.arrow_transfers.to_string()),
                            ("Encoded IPC", format!("{:.2} MiB", metrics.arrow_bytes as f64 / 1_048_576.0)),
                            ("Fallbacks", metrics.arrow_fallbacks.to_string()),
                            ("Errors", metrics.arrow_failures.to_string()),
                        ].into_iter().map(|(label,value)| html! {
                            <div>
                                <dt class="text-xs text-muted">
                                    {label}
                                </dt>
                                <dd class="font-medium tabular-nums">
                                    {value}
                                </dd>
                            </div>
                        })}
                    </dl>
                </section>
            }
            <section class="rounded-lg border border-line p-3">
                <h4 class="mb-3 text-sm font-semibold">{"Responsiveness"}</h4>
                <dl class="grid grid-cols-2 gap-2 text-sm">
                    <div>
                        <dt class="text-xs text-muted">
                            {"Longest heartbeat delay"}
                        </dt>
                        <dd class="font-medium tabular-nums">
                            {format!("{} ms", responsiveness.longest_delay_ms)}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs text-muted">
                            {"Longest measured operation"}
                        </dt>
                        <dd class="font-medium tabular-nums">
                            {format!("{} ms", responsiveness.longest_operation_ms)}
                        </dd>
                    </div>
                </dl>
            </section>
            <section class="space-y-3 rounded-lg border border-line p-3">
                <Button
                    on_click={toggle}
                    expanded={(*expanded).to_string()}
                    controls="simulator-performance-details"
                    class="flex w-full items-center gap-2 text-left text-sm font-medium cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-accent"
                    data={DataAttributes::default().with("data-simulator-performance-toggle", "")}
                >
                    <Icon
                        data={if *expanded { IconData::LUCIDE_CHEVRON_DOWN } else { IconData::LUCIDE_CHEVRON_RIGHT }}
                        width="16px"
                        height="16px"
                    />
                    {"Technical details"}
                </Button>
                <div
                    id="simulator-performance-details"
                    hidden={!*expanded}
                    class="space-y-3"
                >
                    if *expanded {
                        if task.worker_metrics.is_some() {
                            <WorkerMetrics
                                task={task.clone()}
                                ingestion={true}
                            />
                            <WorkerMetrics
                                task={task.clone()}
                                ingestion={false}
                            />
                        }
                        <Responsiveness task={task.clone()} />
                    }
                </div>
            </section>
        </>
    }
}

#[derive(Properties, PartialEq)]
struct WorkerMetricsProps {
    task: SimulatorTaskState,
    ingestion: bool,
}

#[function_component(WorkerMetrics)]
fn worker_metrics(props: &WorkerMetricsProps) -> Html {
    let Some(metrics) = props.task.worker_metrics else {
        return html! {<p class={Typography::BodyMuted.class()}>{"Browser worker measurements unavailable."}</p>};
    };
    let fallback_reason = metrics.last_arrow_fallback.map(|reason| match reason {
        ArrowFallbackReason::Budget { bytes } => format!("{} ({bytes} bytes)", reason.label()),
        _ => reason.label().to_owned(),
    });
    let cleanup_time = if metrics.timed_cleanup_sessions == 0 {
        "—".to_owned()
    } else {
        format!(
            "{:.2} s ({}/{})",
            metrics.cleanup_elapsed_ms as f64 / 1_000.0,
            metrics.timed_cleanup_sessions,
            metrics.cleanup_sessions,
        )
    };
    html! {
        <section
            class={PanelStyle::Compact.class()}
            data-simulator-worker-metrics=""
        >
            <h4 class={Typography::SmallHeading.class()}>
                {if props.ingestion { "Ingestion transport" } else { "DuckDB workers" }}
            </h4>
            if props.ingestion {
                if let Some(reason) = fallback_reason {
                    <p class={Typography::BodyMuted.class()}>
                        {format!("Latest encoder fallback: {reason}")}
                    </p>
                }
            }
            <dl class="grid grid-cols-2 gap-2 text-sm">
                {for (if props.ingestion { vec![
                    ("Arrow encoding", format!("{:.2} s", metrics.arrow_encoding_ms as f64 / 1_000.0)),
                    ("Arrow staging / merge", format!("{:.2} s", metrics.arrow_ingestion_ms as f64 / 1_000.0)),
                    ("Prepared insert steps", metrics.prepared_inserts.to_string()),
                    ("Estimated prepared payload", format!("{:.2} MiB", metrics.estimated_payload_bytes as f64 / 1_048_576.0)),
                    ("Largest planned parameter", format!("{:.1} KiB", metrics.largest_parameter_bytes as f64 / 1024.0)),
                ] } else { vec![
                    ("Sessions opened", metrics.opened.to_string()),
                    ("Recovery attempts", metrics.recovery_attempts.to_string()),
                    ("Recovered batches", metrics.recovered_batches.to_string()),
                    ("Session cleanups", metrics.cleanup_sessions.to_string()),
                    ("Cleanup errors / aborts", metrics.cleanup_failures.to_string()),
                    ("Measured cleanup time", cleanup_time),
                ] }).into_iter().map(|(label, value)| html! {
                    <>
                        <dt class="text-muted">
                            {label}
                        </dt>
                        <dd class="tabular-nums">
                            {value}
                        </dd>
                    </>
                })}
            </dl>
            if props.ingestion { <p class={Typography::Caption.class()}>{"Planned parameter bytes are estimates, excluding retries and projections. Arrow bytes count encoded groups, including failed attempts; neither measures WASM heap usage."}</p> }
        </section>
    }
}

#[function_component(Responsiveness)]
fn responsiveness(props: &ReportTaskProps) -> Html {
    let metrics = &props.task.responsiveness;
    html! {
        <section
            class="space-y-3 rounded-lg border border-line p-3"
            data-simulator-responsiveness=""
        >
            <h4 class={Typography::SmallHeading.class()}>{"UI responsiveness"}</h4>
            <dl class="grid grid-cols-2 gap-2 text-sm sm:grid-cols-3">
                {for [
                    ("Delayed heartbeats", metrics.heartbeat_delays.to_string()),
                    ("Slow operations", metrics.slow_operations.to_string()),
                    ("Measured excess over 50 ms", format!("{} ms", metrics.measured_excess_ms)),
                    ("Accepted progress updates", metrics.progress_updates.to_string()),
                ].into_iter().map(|(label, value)| html! {
                    <div>
                        <dt class="text-muted">
                            {label}
                        </dt>
                        <dd class="tabular-nums">
                            {value}
                        </dd>
                    </div>
                })}
            </dl>
            if !metrics.recent.is_empty() {
                <div
                    class="space-y-2"
                    aria-label="Recent responsiveness samples"
                >
                    {for metrics.recent.iter().rev().map(|sample| {
                        let maximum = metrics.longest_delay_ms.max(metrics.longest_operation_ms).max(1);
                        let batch = if sample.batch == 0 { String::new() } else { format!(" · Batch {}", sample.batch) };
                        html! {
                            <div class="space-y-1 text-xs">
                                <div class="flex flex-wrap justify-between gap-2">
                                    <span>{sample.operation.label()}</span>
                                    <span class="tabular-nums">
                                        {format!("{:.1}s · {} · {}%{} · {} ms", sample.run_elapsed_ms as f64 / 1000.0, sample.stage.label(), sample.progress, batch, sample.elapsed_ms)}
                                    </span>
                                </div>
                                <div class="h-1.5 overflow-hidden rounded-full bg-raised">
                                    <div
                                        class="h-full bg-accent"
                                        style={format!("width: {:.2}%", sample.elapsed_ms as f64 * 100.0 / maximum as f64)}
                                    />
                                </div>
                            </div>
                        }
                    })}
                </div>
            }
            <p class={Typography::Caption.class()}>
                {"Foreground heartbeat excess over 100 ms and named synchronous operations of at least 50 ms. The last 32 samples are retained. Heartbeat delays can overlap measured work; they are not browser Long Tasks or proof of a specific cause. Stage, batch and percentage reflect the last published progress. Batch counts include study-set imports. Progress updates are reducer events, not renders."}
            </p>
        </section>
    }
}
