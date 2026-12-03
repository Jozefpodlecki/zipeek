use std::{collections::BTreeMap, rc::Rc};

use chrono::{DateTime, Utc};

use crate::app::routing::Route;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::simulator::task::SimulatorTaskState;
use crate::simulator::task::TaskPhase;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::engine::SimulatedActivity;

use super::run_log::RunLog;

fn relative_time(then: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let elapsed = now.signed_duration_since(then);
    if elapsed.num_seconds() < 0 {
        return then.format("%d %b %Y").to_string();
    }
    let minutes = elapsed.num_minutes();
    if minutes < 1 {
        "Just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else if elapsed.num_hours() < 24 {
        format!("{} h ago", elapsed.num_hours())
    } else if elapsed.num_days() < 30 {
        format!("{} d ago", elapsed.num_days())
    } else {
        then.format("%d %b %Y").to_string()
    }
}

#[derive(Properties, PartialEq)]
struct StageChartProps {
    label: AttrValue,
    counts: [usize; 7],
}

#[function_component(StageChart)]
fn stage_chart(props: &StageChartProps) -> Html {
    let maximum = props.counts.iter().copied().max().unwrap_or(0).max(1);
    let total: usize = props.counts.iter().sum();
    html! {
        <section class="rounded-xl border border-line bg-surface p-4" data-simulator-stage-chart={props.label.clone()}>
            <div class="flex items-center justify-between gap-2">
                <h5 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                    <Icon data={IconData::LUCIDE_GRADUATION_CAP} width="16px" height="16px" />
                    {&props.label}
                </h5>
                <span class="text-xs tabular-nums text-muted">{format!("{total} items")}</span>
            </div>
            <div class="mt-3 grid grid-cols-7 gap-2">
                {for props.counts.iter().enumerate().map(|(index, count)| {
                    let height = 100.0 * *count as f64 / maximum as f64;
                    html! {
                        <div key={index} class="min-w-0 text-center" title={format!("Day {}: {} items", index + 1, count)}>
                            <span class="text-xs font-semibold tabular-nums text-ink">{count}</span>
                            <div class="mt-1 flex h-20 items-end overflow-hidden rounded bg-raised">
                                <div class="w-full rounded-t bg-accent/80 transition-[height] duration-200 motion-reduce:transition-none"
                                    style={format!("height: {height:.2}%")} />
                            </div>
                            <span class="mt-1 block text-xs text-muted">{format!("D{}", index + 1)}</span>
                        </div>
                    }
                })}
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ActivityTimelineProps {
    scenario: Rc<Scenario>,
}

#[function_component(ActivityTimeline)]
fn activity_timeline(props: &ActivityTimelineProps) -> Html {
    let mut months: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for session in &props.scenario.sessions {
        let key = session.completed_at.format("%Y-%m").to_string();
        let count = months.entry(key).or_default();
        match &session.activity {
            SimulatedActivity::Practice(_) => count.0 += 1,
            SimulatedActivity::Game(_) => count.1 += 1,
        }
    }
    let highest = months
        .values()
        .map(|(practice, games)| *practice + *games)
        .max()
        .unwrap_or(0)
        .max(1);
    html! {
        <section class="rounded-xl border border-line bg-surface p-4" data-simulator-activity-timeline="">
            <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                <Icon data={IconData::LUCIDE_ACTIVITY} width="16px" height="16px" />
                {"Activity over time"}
            </h4>
            <div class="mt-3 grid gap-2" style={format!("grid-template-columns: repeat({}, minmax(0, 1fr))", months.len().max(1))}>
                {for months.iter().map(|(month, (practice, games))| {
                    let total = *practice + *games;
                    let height = 100.0 * total as f64 / highest as f64;
                    let game_share = if total == 0 { 0.0 } else { 100.0 * *games as f64 / total as f64 };
                    html! {
                        <div key={month.clone()} class="min-w-0 text-center" title={format!("{}: {} practice sessions, {} games", month, practice, games)}>
                            <span class="text-xs font-semibold tabular-nums text-ink">{total}</span>
                            <div class="mt-1 flex h-24 items-end rounded bg-raised">
                                <div class="flex w-full flex-col justify-end overflow-hidden rounded-t bg-accent/70"
                                    style={format!("height: {height:.2}%")}>
                                    <div class="w-full bg-accent" style={format!("height: {game_share:.2}%")} />
                                </div>
                            </div>
                            <span class="mt-1 block truncate text-xs text-muted">{month}</span>
                        </div>
                    }
                })}
            </div>
            <p class="mt-2 text-xs text-muted">{"Practice and game sessions per calendar month (UTC)."}</p>
        </section>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResultsTab {
    Execution,
    History,
}

impl ResultsTab {
    const ALL: [Self; 2] = [Self::Execution, Self::History];

    const fn label(self) -> &'static str {
        match self {
            Self::Execution => "Execution",
            Self::History => "History",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Execution => IconData::LUCIDE_TERMINAL,
            Self::History => IconData::LUCIDE_HISTORY,
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct ResultsPanelProps {
    pub configuration: ScenarioConfiguration,
    pub task: SimulatorTaskState,
}

#[function_component(ResultsPanel)]
pub(super) fn results_panel(props: &ResultsPanelProps) -> Html {
    let selected = use_state(|| ResultsTab::Execution);
    let task = &props.task;

    html! {
        <section data-simulator-results="" class="space-y-4">
            <nav aria-label="Simulation results sections" class="flex flex-wrap gap-2" role="tablist">
                {for ResultsTab::ALL.into_iter().map(|tab| {
                    let active = *selected == tab;
                    let selected = selected.clone();
                    let onclick = Callback::from(move |_: MouseEvent| selected.set(tab));
                    html! {
                        <button key={tab.label()} type="button" role="tab" aria-selected={active.to_string()} {onclick}
                            class={classes!(
                                "inline-flex", "items-center", "gap-2", "rounded-lg", "border",
                                "px-3", "py-2", "text-sm", "font-medium", "focus-visible:outline-2", "focus-visible:outline-accent",
                                if active { "border-accent bg-accent-soft text-ink" } else { "border-line bg-surface text-muted hover:bg-raised" },
                            )}>
                            <Icon data={tab.icon()} width="16px" height="16px" />
                            {tab.label()}
                        </button>
                    }
                })}
            </nav>
            if *selected == ResultsTab::Execution {
                <ExecutionReport task={task.clone()} configuration={props.configuration} />
            } else {
                <HistoryReport scenario={task.scenario.clone()} configuration={props.configuration} />
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ExecutionReportProps {
    task: SimulatorTaskState,
    configuration: ScenarioConfiguration,
}

#[function_component(ExecutionReport)]
fn execution_report(props: &ExecutionReportProps) -> Html {
    let task = &props.task;
    let label = match task.phase {
        TaskPhase::Idle => "Ready",
        TaskPhase::Running => "Simulating",
        TaskPhase::Stopping => "Stopping",
        TaskPhase::Complete => "Complete",
        TaskPhase::Failed => "Failed",
        TaskPhase::Stopped => "Stopped",
    };
    html! {
        <div class="space-y-4" data-simulator-execution="">
            <div class="rounded-xl border border-line bg-surface p-4">
                <div class="flex items-center justify-between gap-3">
                    <div class="flex items-center gap-2">
                        <Icon data={IconData::LUCIDE_GAMEPAD_2} width="18px" height="18px" />
                        <h4 class="text-sm font-semibold text-ink">{label}</h4>
                    </div>
                    <span class="text-sm font-semibold tabular-nums text-ink">{format!("{}%", task.progress)}</span>
                </div>
                <div class="mt-3 h-2 overflow-hidden rounded-full bg-raised" role="progressbar"
                    aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100"
                    aria-valuenow={task.progress.to_string()}>
                    <div class="h-full rounded-full bg-accent transition-[width] duration-200"
                        style={format!("width: {}%", task.progress)} />
                </div>
                <p class="mt-2 text-xs text-muted">
                    {if task.phase == TaskPhase::Idle {
                        format!("Ready to generate {} months of learner activity", props.configuration.months)
                    } else {
                        task.stage.to_owned()
                    }}
                </p>
            </div>
            if task.phase != TaskPhase::Idle {
                <section class="rounded-xl border border-line bg-surface p-4" data-simulator-run-identity="">
                    <h4 class="text-sm font-semibold">{"Run settings"}</h4>
                    <p class="mt-2 text-xs text-muted">{format!("Seed {} ? {} months ? End {}", props.configuration.seed, props.configuration.months, task.end_at.map(|date| date.format("%Y-%m-%d %H:%M UTC").to_string()).unwrap_or_else(|| "Unavailable".into()))}</p>
                    <p class="mt-2 text-sm text-muted" data-simulator-storage-status="">{task.storage_message()}</p>
                    <Link<Route> to={Route::Stats} classes="mt-3 inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm text-ink no-underline hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"><Icon data={IconData::LUCIDE_ACTIVITY} width="16px" />{"Open statistics"}</Link<Route>>
                </section>
            }
            if let Some(error) = &task.error {
                <div role="alert" data-simulator-error="" class="flex gap-3 rounded-xl border border-line bg-raised p-4 text-sm text-ink">
                    <Icon data={IconData::LUCIDE_INFO} width="18px" height="18px" />
                    <div class="min-w-0 space-y-1">
                        <p class="font-semibold">{"Simulation failed"}</p>
                        <p class="break-words text-muted">{error}</p>
                    </div>
                </div>
            }
            if let Some(audit) = task.recording_audit {
                <section data-simulator-recording-audit="" class="rounded-xl border border-line bg-surface p-4">
                    <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                        <Icon data={IconData::LUCIDE_ACTIVITY} width="16px" height="16px" />
                        {"Recording audit"}
                    </h4>
                    <p class="mt-2 text-xs text-muted">{if task.phase == TaskPhase::Complete { "Generated records were compared with saved evidence and recognition projections." } else { "Confirmed write counts are a lower bound while a run is incomplete. Partial writes may also exist in the current event." }}</p>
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
                    <p class="mt-2 text-xs text-muted">{"Practice verification compares saved session IDs and evidence against the generated scenario. The completed audit also checks game events and recognition projections."}</p>
                </section>
            } else if task.phase == TaskPhase::Idle {
                <div class="rounded-xl border border-line bg-surface p-4" data-simulator-audit-preview="">
                    <div class="flex gap-3">
                        <Icon data={IconData::LUCIDE_INFO} width="18px" height="18px" />
                        <div class="space-y-1 text-sm">
                            <p class="font-semibold text-ink">{"Recording checks begin after Run"}</p>
                            <p class="text-muted">{"Execution compares generated Practice evidence with the saved database records and checks game records, observations and recognition projections."}</p>
                        </div>
                    </div>
                </div>
            }
            if !task.milestones.is_empty() {
                <RunLog milestones={task.milestones.clone()} />
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct HistoryReportProps {
    scenario: Option<Rc<Scenario>>,
    configuration: ScenarioConfiguration,
}

#[function_component(HistoryReport)]
fn history_report(props: &HistoryReportProps) -> Html {
    let Some(value) = props.scenario.as_ref() else {
        return html! {
            <div data-simulator-history-preview="" class="rounded-xl border border-line bg-surface p-4">
                <h4 class="text-sm font-semibold text-ink">{"Planned learner history"}</h4>
                <dl class="mt-3 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
                    {for [
                        ("Vocabulary", props.configuration.vocabulary_items),
                        ("Hanzi", props.configuration.hanzi_items),
                        ("Radicals", props.configuration.radical_items),
                        ("Grammar", props.configuration.grammar_items),
                    ].into_iter().map(|(name, count)| html! {
                        <div key={name} class="rounded-lg bg-raised p-3">
                            <dt class="text-xs text-muted">{name}</dt>
                            <dd class="mt-1 text-lg font-semibold tabular-nums text-ink">{count}</dd>
                        </div>
                    })}
                </dl>
                <div class="mt-4 space-y-2" data-simulator-planned-timeline="">
                    <div class="flex items-center gap-2 text-sm font-medium text-ink">
                        <Icon data={IconData::LUCIDE_CLOCK} width="16px" height="16px" />
                        {format!("{} months of activity", props.configuration.months)}
                    </div>
                    <div class="grid gap-1" style={format!("grid-template-columns: repeat({}, minmax(0, 1fr))", props.configuration.months)}>
                        {for (0..props.configuration.months).map(|month| html! {
                            <div key={month} class="rounded bg-accent-soft px-1 py-2 text-center text-xs text-ink">
                                {format!("Month {}", month + 1)}
                            </div>
                        })}
                    </div>
                    <p class="text-xs text-muted">{"The run will build dated practice and game sessions across this period."}</p>
                </div>
                <details class="mt-3 text-xs text-muted" data-simulator-seed="">
                    <summary class="cursor-pointer">{"Reproducibility"}</summary>
                    <p class="mt-2">{format!("Seed {} reproduces the same synthetic scenario when the end date, configuration and generator version stay unchanged.", props.configuration.seed)}</p>
                </details>
            </div>
        };
    };
    let now = Utc::now();
    let practice_sessions = value
        .sessions
        .iter()
        .filter(|session| matches!(session.activity, SimulatedActivity::Practice(_)))
        .count();
    html! {
        <div class="space-y-4" data-simulator-history="">
            <section class="rounded-xl border border-line bg-surface p-4">
                <h4 class="text-sm font-semibold text-ink">{"Generated history"}</h4>
                <dl class="mt-3 grid grid-cols-2 gap-3 xl:grid-cols-4">
                    {for [
                        ("Practice sessions", practice_sessions),
                        ("Game completions", value.game_visits),
                        ("Recognition credits", value.correct_recognitions),
                        ("Incorrect attempts", value.failed_attempts),
                    ].into_iter().map(|(name, count)| html! {
                        <div key={name} class="rounded-lg bg-raised p-3">
                            <dt class="text-xs text-muted">{name}</dt>
                            <dd class="mt-1 text-lg font-semibold tabular-nums text-ink">{count}</dd>
                        </div>
                    })}
                </dl>
                <div class="mt-3 flex items-center gap-2 text-xs text-muted" data-simulator-history-period="">
                    <Icon data={IconData::LUCIDE_CLOCK} width="16px" height="16px" />
                    <span>{format!("{} to {}", value.earliest.format("%d %b %Y"), value.latest.format("%d %b %Y"))}</span>
                    <span>{"· UTC"}</span>
                </div>
            </section>
            <ActivityTimeline scenario={value.clone()} />
            <div class="grid gap-3 lg:grid-cols-2" data-simulator-recognition-stages="">
                <StageChart label="Hanzi recognition" counts={value.stage_counts} />
                <StageChart label="Vocabulary recognition" counts={value.word_stage_counts} />
            </div>
            <section class="rounded-xl border border-line bg-surface p-4">
                <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                    <Icon data={IconData::LUCIDE_HISTORY} width="16px" height="16px" />
                    {"Recent sessions"}
                </h4>
                <ul class="mt-2 divide-y divide-line text-sm">
                    {for value.sessions.iter().rev().take(12).map(|session| {
                        let (icon, label) = match &session.activity {
                            SimulatedActivity::Practice(attempts) => (
                                IconData::LUCIDE_BOOK_OPEN,
                                format!("Practice · {} attempts", attempts.len()),
                            ),
                            SimulatedActivity::Game(result) => (
                                IconData::LUCIDE_GAMEPAD_2,
                                format!("{} · {}/{} rounds", result.game().title(), result.correct_rounds(), result.round_count()),
                            ),
                        };
                        let timestamp = session.completed_at.format("%Y-%m-%d %H:%M UTC").to_string();
                        let relative = relative_time(session.completed_at, now);
                        html! {
                            <li class="flex flex-wrap items-center justify-between gap-2 py-2" data-simulator-session="">
                                <span class="inline-flex items-center gap-2 text-ink">
                                    <Icon data={icon} width="16px" height="16px" />
                                    {label}
                                </span>
                                <time datetime={session.completed_at.to_rfc3339()} title={timestamp}
                                    data-simulator-session-timestamp={session.completed_at.to_rfc3339()}
                                    class="text-xs tabular-nums text-muted">{relative}</time>
                            </li>
                        }
                    })}
                </ul>
            </section>
        </div>
    }
}
