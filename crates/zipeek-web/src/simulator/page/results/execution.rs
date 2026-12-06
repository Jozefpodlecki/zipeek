use crate::app::Route;
use crate::platform::browser::use_browser_navigator;
use crate::platform::performance_clock::use_performance_clock;
use crate::shared::notifications::use_notification_service;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::task::{RunMode, SimulatorStage, SimulatorTaskState, StoragePhase, TaskPhase};
use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_browser::clipboard::copy_hanzi;

use super::super::run_log::RunLog;

#[derive(Properties, PartialEq)]
pub struct ExecutionReportProps {
    pub task: SimulatorTaskState,
    pub configuration: ScenarioConfiguration,
}

#[function_component(ExecutionReport)]
pub fn execution_report(props: &ExecutionReportProps) -> Html {
    let history = use_state(|| false);
    let on_execution = {
        let history = history.clone();
        Callback::from(move |_: MouseEvent| history.set(false))
    };
    let on_history = {
        let history = history.clone();
        Callback::from(move |_: MouseEvent| history.set(true))
    };
    html! {
        <div class="space-y-3">
            <nav aria-label="Report sections" class="flex gap-2 border-b border-line pb-2">
                <button type="button" onclick={on_execution} aria-pressed={(!*history).to_string()} class="rounded-lg border border-line px-3 py-2 text-sm">{"Execution"}</button>
                <button type="button" onclick={on_history} disabled={props.task.scenario.is_none() || props.task.running()} aria-pressed={(*history).to_string()} class="rounded-lg border border-line px-3 py-2 text-sm disabled:opacity-40">{"Generated learning"}</button>
            </nav>
            if *history && !props.task.running() {
                <super::history::HistoryReport scenario={props.task.scenario.clone()} />
            } else {
                <ExecutionDetails task={props.task.clone()} configuration={props.configuration} />
            }
        </div>
    }
}

#[function_component(ExecutionDetails)]
fn execution_details(props: &ExecutionReportProps) -> Html {
    let task = &props.task;
    let clipboard = use_browser_navigator().clipboard();
    let notifications = use_notification_service();
    let on_copy = {
        let report = task.failure_report();
        Callback::from(move |_: MouseEvent| {
            if let Some(report) = report.clone() {
                let clipboard = clipboard.clone();
                let notifications = notifications.clone();
                spawn_local(async move {
                    match copy_hanzi(&clipboard, &report).await {
                        Ok(()) => notifications.success("Simulation report copied"),
                        Err(_) => notifications.error("Could not copy simulation report"),
                    }
                });
            }
        })
    };
    let end_at = task
        .end_at
        .map(|date| date.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "Unavailable".into());
    html! {
        <div class="space-y-3" data-simulator-execution="" data-simulator-stage={task.stage.label()}>
            <ExecutionProgress task={props.task.clone()} />
            if let Some(error) = &task.error {
                <section data-simulator-error="" class="space-y-2 rounded-lg border border-line bg-raised p-3" role="alert">
                    <div class="flex items-center gap-2 text-sm font-semibold">
                        <Icon data={IconData::LUCIDE_INFO} width="18px" height="18px" />
                        {"Execution failed"}
                    </div>
                    <p class="break-all text-xs tabular-nums text-muted">{error.code()}</p>
                    <p class="text-sm text-muted" data-simulator-storage-status="">{task.storage_message()}</p>
                    <details open={true} class="space-y-2">
                        <summary class="cursor-theme-pointer text-sm font-medium">{"Technical details"}</summary>
                        <p class="max-h-48 overflow-y-auto whitespace-pre-wrap break-words text-xs">{error.to_string()}</p>
                    </details>
                    <button type="button" onclick={on_copy} class="inline-flex items-center gap-2 rounded-md border border-line px-3 py-2 text-sm hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" />
                        {"Copy report"}
                    </button>
                </section>
            }
            if task.phase != TaskPhase::Idle {
                if task.error.is_none() {
                    <p class="border-t border-line pt-3 text-sm" data-simulator-storage-status="">{task.storage_message()}</p>
                }
                <details data-simulator-run-identity="" class="border-t border-line pt-2 text-sm">
                    <summary class="cursor-theme-pointer font-medium">{"Run configuration"}</summary>
                    <dl class="mt-2 grid grid-cols-2 gap-2 text-sm">
                        <dt class="text-muted">{"Seed"}</dt><dd class="break-all">{props.configuration.seed}</dd>
                        <dt class="text-muted">{"End"}</dt><dd>{end_at}</dd>
                        <dt class="text-muted">{"Duration (months)"}</dt><dd>{props.configuration.months}</dd>
                        <dt class="text-muted">{"Vocabulary"}</dt><dd>{props.configuration.vocabulary_items}</dd>
                        <dt class="text-muted">{"Hanzi"}</dt><dd>{props.configuration.hanzi_items}</dd>
                        <dt class="text-muted">{"Radicals"}</dt><dd>{props.configuration.radical_items}</dd>
                        <dt class="text-muted">{"Grammar"}</dt><dd>{props.configuration.grammar_items}</dd>
                        <dt class="text-muted">{"Session spacing"}</dt><dd>{format!("{} hours", props.configuration.session_spacing_hours)}</dd>
                        <dt class="text-muted">{"Practice duration"}</dt><dd>{format!("{} minutes", props.configuration.practice_duration_minutes)}</dd>
                        <dt class="text-muted">{"Revision interval"}</dt><dd>{format!("{}–{} days", props.configuration.revisit_min_days, props.configuration.revisit_max_days)}</dd>
                        <dt class="text-muted">{"Repeated practice"}</dt><dd>{if props.configuration.repeated_practice { "Enabled" } else { "Disabled" }}</dd>
                    </dl>
                </details>
                if task.storage_phase == StoragePhase::Verified {
                    <Link<Route> to={Route::Stats} classes="inline-flex items-center gap-2 text-sm underline focus-visible:outline-2 focus-visible:outline-accent">{"Open statistics"}</Link<Route>>
                }
            }
            if let Some(audit) = task.recording_audit {
                <section data-simulator-recording-audit="" class="border-t border-line pt-3">
                    <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                        <Icon data={IconData::LUCIDE_ACTIVITY} width="16px" height="16px" />
                        {"Recording audit"}
                    </h4>
                    <div class="mt-3 overflow-x-auto"><table class="w-full text-left text-sm"><caption class="sr-only">{"Written and verified simulation records"}</caption><thead class="text-xs text-muted"><tr><th scope="col" class="py-2">{"Record type"}</th><th scope="col" title="Counts reflect completed batches">{"Written"}</th><th scope="col">{"Verified"}</th></tr></thead><tbody>{for [
                        ("Practice", audit.practice_records, audit.verified_practice_records),
                        ("Games", audit.game_records, audit.verified_game_records),
                        ("Study sets", audit.study_set_records, audit.verified_study_set_records),
                        ("Observations", audit.observation_records, audit.verified_observation_records),
                    ].map(|(label,written,verified)| html!{<tr class="border-t border-line"><th scope="row" class="py-2 font-normal">{label}</th><td class="tabular-nums">{written}</td><td class="tabular-nums">{if task.phase == TaskPhase::Complete { verified.to_string() } else { "Pending".into() }}</td></tr>})}</tbody></table></div>
                    <p class="mt-3 text-xs text-muted">{format!("{} recognition projection records verified", audit.projection_records)}</p>
                    if task.phase == TaskPhase::Complete && audit.has_discrepancies() {
                        <div class="mt-3 flex gap-2 rounded-lg border border-line bg-raised p-3" data-simulator-discrepancy="missing-game-journal">
                            <Icon data={IconData::LUCIDE_INFO} width="17px" height="17px" />
                            <div class="min-w-0 space-y-1 text-xs">
                                <p class="font-semibold text-ink">{"Game recording pathway missing"}</p>
                                <p class="text-muted">{format!("{} simulated game completions cannot be verified. Inspect the run error and saved evidence for the mismatch.", audit.missing_game_events)}</p>
                            </div>
                        </div>
                    }

                </section>
            }
            if !task.milestones.is_empty() {
                <RunLog milestones={task.milestones.clone()} />
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ExecutionProgressProps {
    task: SimulatorTaskState,
}

#[function_component(ExecutionProgress)]
fn execution_progress(props: &ExecutionProgressProps) -> Html {
    let task = &props.task;
    let clock = use_performance_clock();
    let tick = use_state_eq(|| 0_u64);
    {
        let clock = clock.clone();
        let tick = tick.clone();
        use_effect_with(task.running(), move |running| {
            let interval = (*running)
                .then(|| Interval::new(1000, move || tick.set(clock.now_ms() as u64)));
            move || drop(interval)
        });
    }
    let delta = task.live_delta_ms(clock.now_ms() as u64);
    let elapsed = task.elapsed_ms.saturating_add(delta);
    let stage_elapsed = |stage| {
        task.timings
            .iter()
            .find(|timing| timing.stage == stage)
            .map_or(0, |timing| timing.elapsed_ms)
            .saturating_add(if task.stage == stage { delta } else { 0 })
    };
    let committed = task.recording_audit.map_or(0, |audit| {
        audit.practice_records + audit.game_records + audit.study_set_records
    });
    let recording_ms = stage_elapsed(SimulatorStage::Recording);
    let throughput = if recording_ms > 0 {
        format!("{:.1}", committed as f64 * 1000.0 / recording_ms as f64)
    } else {
        "—".into()
    };
    let label = match task.phase {
        TaskPhase::Idle => "Ready",
        TaskPhase::Running => task.stage.label(),
        TaskPhase::Stopping => "Stopping",
        TaskPhase::Complete if task.mode == RunMode::Preview => "Generated scenario · history unchanged",
        TaskPhase::Complete => "Simulation verified",
        TaskPhase::Failed => "Simulation failed",
        TaskPhase::Stopped => "Simulation stopped",
    };
    let show_progress = task.running() || task.progress > 0;
    html! {
        <>
            <div class="sticky top-0 z-10 space-y-3 rounded-lg bg-surface p-2 backdrop-blur-md" data-simulator-live-progress="">
                <div class="flex items-center justify-between gap-3">
                    <h4 class="font-semibold" role="status">{label}</h4>
                    if show_progress {
                        <span class="text-xl font-semibold tabular-nums">{format!("{}%", task.progress)}</span>
                    }
                </div>
                if show_progress {
                    <div class="h-6 overflow-hidden rounded-md bg-raised" role="progressbar" aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100" aria-valuenow={task.progress.to_string()}>
                        <div class="h-full rounded-md bg-accent transition-[width] duration-200 motion-reduce:transition-none" style={format!("width: {}%", task.progress)} />
                    </div>
                }
                if let Some((completed, total)) = task.batch_statements {
                    <div class="space-y-1" title="Completed SQL statements in the current transaction; records are not yet committed.">
                        <div class="flex items-center justify-between gap-2 text-xs text-muted">
                            <span>{"Batch SQL statements"}</span><span class="tabular-nums">{format!("{completed}/{total}")}</span>
                        </div>
                        <div class="h-2 overflow-hidden rounded-full bg-raised" role="progressbar" aria-label="Current batch SQL statements" aria-valuemin="0" aria-valuemax={total.to_string()} aria-valuenow={completed.to_string()}>
                            <div class="h-full rounded-full bg-accent/60 transition-[width] duration-200 motion-reduce:transition-none" style={format!("width: {:.2}%", completed as f64 * 100.0 / total as f64)} />
                        </div>
                    </div>
                }
                if task.phase != TaskPhase::Idle {
                    <div class="grid grid-cols-3 gap-2">
                        {for [("Elapsed", format!("{:02}:{:02}", elapsed / 60_000, elapsed / 1000 % 60), "elapsed"), ("Committed", committed.to_string(), "committed"), ("Records/s", throughput, "throughput")].into_iter().map(|(label, value, metric)| html! {
                            <div class="min-w-0 rounded-lg border border-line bg-raised p-3" data-simulator-metric={metric}>
                                <p class="text-xs text-muted">{label}</p><p class="text-lg font-semibold tabular-nums md:text-xl">{value}</p>
                            </div>
                        })}
                    </div>
                }
            </div>
            if task.phase != TaskPhase::Idle {
                <section class="space-y-2 rounded-lg border border-line p-3" aria-label="Execution timings">
                    {for task.timings.iter().map(|timing| timing.stage).filter(|stage| *stage != SimulatorStage::Complete && *stage != task.stage).map(|stage| html! {
                        <div class="flex items-center justify-between gap-2 text-sm"><span>{stage.label()}</span><span class="tabular-nums text-muted">{format!("{:.1}s", stage_elapsed(stage) as f64 / 1000.0)}</span></div>
                    })}
                    if task.stage != SimulatorStage::Complete {
                        <div class="flex items-center justify-between gap-2 text-sm"><span>{task.stage.label()}</span><span class="tabular-nums text-muted">{format!("{:.1}s", stage_elapsed(task.stage) as f64 / 1000.0)}</span></div>
                    }
                </section>
            }
        </>
    }
}
