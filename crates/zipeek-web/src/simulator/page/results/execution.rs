use crate::app::Route;
use crate::platform::browser::use_browser_navigator;
use crate::shared::notifications::use_notification_service;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::task::{RunMode, SimulatorTaskState, StoragePhase, TaskPhase};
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
    let label = match task.phase {
        TaskPhase::Idle => "Ready",
        TaskPhase::Running => "Simulation running",
        TaskPhase::Stopping => "Stopping",
        TaskPhase::Complete if task.mode == RunMode::Preview => "Preview ready",
        TaskPhase::Complete => "Simulation verified",
        TaskPhase::Failed => "Simulation failed",
        TaskPhase::Stopped => "Simulation stopped",
    };
    let end_at = task
        .end_at
        .map(|date| date.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "Unavailable".into());
    html! {
        <div class="space-y-3" data-simulator-execution="" data-simulator-stage={task.stage.label()}>
            <div class="space-y-2" role="status">
                <h4 class="font-semibold">{label}</h4>
                if !matches!(task.phase, TaskPhase::Idle | TaskPhase::Complete) {
                    <p class="text-sm text-muted">{format!("{} · {}%", task.stage.label(), task.progress)}</p>
                }
                if task.running() {
                    <div class="h-2 overflow-hidden rounded-full bg-raised" role="progressbar" aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100" aria-valuenow={task.progress.to_string()}>
                        <div class="h-full rounded-full bg-accent" style={format!("width: {}%", task.progress)} />
                    </div>
                }
            </div>
            if task.phase != TaskPhase::Idle {
                <div class="grid grid-cols-2 gap-2">
                    <div class="rounded-lg border border-line bg-raised p-3"><p class="text-xs text-muted">{"Elapsed (last update)"}</p><p class="text-xl font-semibold tabular-nums">{format!("{:02}:{:02}", task.elapsed_ms / 60_000, task.elapsed_ms / 1000 % 60)}</p></div>
                    <div class="rounded-lg border border-line bg-raised p-3"><p class="text-xs text-muted">{"Committed events"}</p><p class="text-xl font-semibold tabular-nums">{task.recording_audit.map_or(0, |audit| audit.practice_records + audit.game_records + audit.study_set_records)}</p></div>
                </div>
                <section class="rounded-lg border border-line p-3 space-y-2" aria-label="Execution timings">
                    {for task.timings.iter().filter(|timing| timing.stage != crate::simulator::task::SimulatorStage::Complete).map(|timing| html! {<div class="flex items-center justify-between gap-2 text-sm"><span>{timing.stage.label()}</span><span class="tabular-nums text-muted">{format!("{:.1}s", timing.elapsed_ms as f64 / 1000.0)}</span></div>})}
                    if let Some(audit) = task.recording_audit {
                        if let Some(recording) = task.timings.iter().find(|timing| timing.stage == crate::simulator::task::SimulatorStage::Recording && timing.elapsed_ms > 0) {
                            <p class="border-t border-line pt-2 text-xs text-muted">{format!("{:.1} committed events/s", (audit.practice_records + audit.game_records + audit.study_set_records) as f64 * 1000.0 / recording.elapsed_ms as f64)}</p>
                        }
                    }
                </section>
            }
            if let Some(error) = &task.error {
                <section data-simulator-error="" class="space-y-2" role="alert">
                    <p class="break-words text-sm font-medium">{error.to_string()}</p>
                    <button type="button" onclick={on_copy} class="inline-flex items-center gap-2 rounded-md border border-line px-3 py-2 text-sm hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" />
                        {"Copy report"}
                    </button>
                </section>
            }
            if task.phase != TaskPhase::Idle {
                <p class="border-t border-line pt-3 text-sm" data-simulator-storage-status="">{task.storage_message()}</p>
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
                    <p class="mt-2 text-xs text-muted">{if task.phase == TaskPhase::Complete { "Generated records were compared with saved evidence and recognition projections." } else { "Counts reflect completed batches." }}</p>
                    <div class="mt-3 grid grid-cols-3 gap-2">{for [("Practice", audit.practice_records), ("Games", audit.game_records), ("Study sets", audit.study_set_records)].map(|(label,count)| html! {<div class="rounded-lg border border-line bg-raised p-3"><p class="text-xl font-semibold tabular-nums">{count}</p><p class="text-xs text-muted">{label}</p></div>})}</div>
                    <div class="mt-3 overflow-x-auto"><table class="w-full text-left text-sm"><caption class="sr-only">{"Written and verified simulation records"}</caption><thead class="text-xs text-muted"><tr><th scope="col" class="py-2">{"Record type"}</th><th scope="col">{"Written"}</th><th scope="col">{"Verified"}</th></tr></thead><tbody>{for [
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
