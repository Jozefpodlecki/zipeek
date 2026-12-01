use std::{cell::Cell, rc::Rc};

use chrono::{DateTime, Utc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::{
    components::learning_simulator_task::{SimulatorTaskContext, TaskPhase},
    hooks::use_app_environment,
    services::learning_history,
};

use super::projection::{ActivitySnapshot, RecordedStatsError, decode_rows};
use super::{capabilities::{Capabilities, EvidenceInsights}, trend::ActivityTrend};

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecordedTab {
    Overview,
    Exercises,
    Items,
    Evidence,
    Insights,
    History,
}

impl RecordedTab {
    const ALL: [Self; 6] = [
        Self::Overview,
        Self::Exercises,
        Self::Items,
        Self::Evidence,
        Self::Insights,
        Self::History,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Exercises => "Exercises",
            Self::Items => "Recorded items",
            Self::Evidence => "Skills evidence",
            Self::Insights => "Needs attention",
            Self::History => "History",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Exercises => "exercises",
            Self::Items => "items",
            Self::Evidence => "evidence",
            Self::Insights => "insights",
            Self::History => "history",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Overview => IconData::LUCIDE_LAYOUT_GRID,
            Self::Exercises => IconData::LUCIDE_LAYERS,
            Self::Items => IconData::LUCIDE_BOOK_OPEN,
            Self::Evidence => IconData::LUCIDE_LAYERS,
            Self::Insights => IconData::LUCIDE_SEARCH,
            Self::History => IconData::LUCIDE_CLOCK,
        }
    }
}

fn exercise_title(slug: &str) -> String {
    zipeek_simulator::Exercise::from_slug(slug)
        .map(|exercise| exercise.title().to_owned())
        .unwrap_or_else(|| slug.replace('-', " "))
}

fn relative_date(date: DateTime<Utc>) -> String {
    let elapsed = Utc::now().signed_duration_since(date);
    if elapsed.num_seconds() < 0 {
        return date.format("%d %b %Y").to_string();
    }
    if elapsed.num_minutes() < 1 {
        "Just now".to_owned()
    } else if elapsed.num_hours() < 1 {
        format!("{} min ago", elapsed.num_minutes())
    } else if elapsed.num_days() < 1 {
        format!("{} hr ago", elapsed.num_hours())
    } else if elapsed.num_days() < 30 {
        format!("{} days ago", elapsed.num_days())
    } else {
        date.format("%d %b %Y").to_string()
    }
}

#[function_component(RecordedActivity)]
pub(crate) fn recorded_activity() -> Html {
    let environment = use_app_environment();
    let simulator = use_context::<SimulatorTaskContext>();
    let task_phase = simulator.map(|context| context.state.phase);
    let state = use_state(|| None::<(u32, Result<ActivitySnapshot, String>)>);
    let retry = use_state(|| 0u32);
    let tab = use_state(|| RecordedTab::Overview);
    {
        let document = environment.document.clone();
        let database = environment.services.database();
        let state = state.clone();
        use_effect_with((*retry, task_phase), move |(attempt, phase)| {
            let attempt = *attempt;
            let alive = Rc::new(Cell::new(true));
            if !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping)) {
                let active = alive.clone();
                state.set(None);
                spawn_local(async move {
                    let result = learning_history::recorded_rows(&database, &document)
                        .await
                        .map_err(|error| error.to_string())
                        .and_then(|rows| {
                            decode_rows(rows)
                                .map_err(|error: RecordedStatsError| error.to_string())
                        });
                    if active.get() {
                        state.set(Some((attempt, result)));
                    }
                });
            }
            move || alive.set(false)
        });
    }
    let on_refresh = {
        let retry = retry.clone();
        Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)))
    };
    let current = state
        .as_ref()
        .filter(|(attempt, _)| *attempt == *retry)
        .map(|(_, result)| result);

    html! {
        <section class="space-y-4" data-stats-recorded-activity="">
            <header class="flex items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold text-ink">{"Your learning activity"}</h2>
                    <p class="text-xs text-muted">{"Based on saved Practice sessions, including simulated histories."}</p>
                </div>
                <button type="button" onclick={on_refresh} aria-label="Refresh saved activity" title="Refresh saved activity"
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="18" height="18" />
                </button>
            </header>
            {match current {
                None => html! { <p role="status" class="rounded-xl border border-line bg-surface p-4 text-sm text-muted">{"Loading recorded activity…"}</p> },
                Some(Err(error)) => html! {
                    <p role="alert" class="rounded-xl border border-line bg-surface p-4 text-sm text-ink" data-stats-recorded-error="">{error}</p>
                },
                Some(Ok(snapshot)) if snapshot.sessions == 0 => html! {
                    <div class="rounded-xl border border-line bg-surface p-6">
                        <p class="font-medium text-ink">{"No recorded Practice sessions"}</p>
                        <p class="mt-1 text-sm text-muted">{"Complete a saved Practice session or run the Learning Simulator in Development Diagnostics to populate this dashboard."}</p>
                    </div>
                },
                Some(Ok(snapshot)) => html! {
                    <>
                        <div role="tablist" aria-label="Recorded statistics sections" class="flex flex-wrap gap-2">
                            {for RecordedTab::ALL.map(|target| {
                                let active = *tab == target;
                                let tab = tab.clone();
                                let onclick = Callback::from(move |_: MouseEvent| tab.set(target));
                                html! {
                                    <button key={target.key()} type="button" role="tab" aria-selected={active.to_string()}
                                        data-stats-recorded-tab={target.key()} {onclick}
                                        class={classes!("inline-flex", "min-h-10", "items-center", "gap-2", "rounded-lg", "border", "px-3", "text-sm", "font-semibold", "focus-visible:outline-2", "focus-visible:outline-accent", if active {"border-accent bg-raised text-ink"} else {"border-line bg-surface text-muted hover:text-ink"})}>
                                        <Icon data={target.icon()} width="16" height="16" />
                                        {target.label()}
                                    </button>
                                }
                            })}
                        </div>
                        <section role="tabpanel" data-stats-recorded-panel={tab.key()}>
                            {match *tab {
                                RecordedTab::Overview => html! { <Overview snapshot={snapshot.clone()} /> },
                                RecordedTab::Exercises => html! { <Exercises snapshot={snapshot.clone()} /> },
                                RecordedTab::Items => html! { <Items snapshot={snapshot.clone()} /> },
                                RecordedTab::Evidence => html! { <Capabilities snapshot={snapshot.clone()} /> },
                                RecordedTab::Insights => html! { <EvidenceInsights snapshot={snapshot.clone()} /> },
                                RecordedTab::History => html! { <History snapshot={snapshot.clone()} /> },
                            }}
                        </section>
                    </>
                },
            }}
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct SnapshotProps {
    snapshot: ActivitySnapshot,
}

#[function_component(Overview)]
fn overview(props: &SnapshotProps) -> Html {
    let snapshot = &props.snapshot;
    let maximum = snapshot.monthly_sessions.iter().map(|(_, count)| *count).max().unwrap_or(1).max(1);
    html! {
        <div class="space-y-4" data-stats-recorded-overview="">
            <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
                {for [
                    ("Sessions", snapshot.sessions),
                    ("Practice steps", snapshot.attempts),
                    ("Active days", snapshot.active_days),
                    ("Assessed items", snapshot.items.len()),
                ].into_iter().map(|(label, value)| html! {
                    <div key={label} class="rounded-xl border border-line bg-surface p-4">
                        <p class="text-xs text-muted">{label}</p>
                        <p class="mt-2 text-2xl font-semibold tabular-nums text-ink">{value}</p>
                    </div>
                })}
            </div>
            <div class="rounded-xl border border-line bg-surface p-4" data-stats-monthly-activity="">
                <h3 class="font-semibold text-ink">{"Sessions over time"}</h3>
                <p class="text-xs text-muted">{"Saved Practice sessions by UTC month"}</p>
                <div class="mt-5 grid h-44 grid-cols-6 items-end gap-3 border-b border-line pb-2">
                    {for snapshot.monthly_sessions.iter().map(|(month, count)| {
                        let height = (*count * 100 / maximum).max(if *count == 0 { 0 } else { 3 });
                        html! {
                            <div key={month.clone()} class="flex h-full min-w-0 flex-col items-center justify-end gap-2">
                                <span class="text-xs tabular-nums text-muted">{count}</span>
                                <div class="w-full max-w-24 rounded-t-md bg-accent/70" style={format!("height: {height}%")} title={format!("{month}: {count} sessions")} />
                                <span class="text-xs text-muted">{month}</span>
                            </div>
                        }
                    })}
                </div>
            </div>
            <ActivityTrend snapshot={snapshot.clone()} />
            <div class="rounded-xl border border-line bg-surface p-4">
                <h3 class="font-semibold text-ink">{"Recorded outcomes"}</h3>
                <p class="mt-2 text-sm text-muted">{format!("{} assessed steps · {} correct assessed outcomes · {} skipped steps", snapshot.assessed, snapshot.correct, snapshot.skipped)}</p>
                <p class="mt-2 text-xs text-muted">{"These are recorded outcomes, not verified learning mastery. Game completions are not included until their storage journal is implemented."}</p>
            </div>
        </div>
    }
}

#[function_component(Exercises)]
fn exercises(props: &SnapshotProps) -> Html {
    let snapshot = &props.snapshot;
    let maximum = snapshot.exercises.first().map(|item| item.attempts).unwrap_or(1).max(1);
    html! {
        <div class="rounded-xl border border-line bg-surface p-4" data-stats-exercise-breakdown="">
            <h3 class="font-semibold text-ink">{"Practice by exercise"}</h3>
            <div class="mt-4 space-y-3">
                {for snapshot.exercises.iter().map(|item| {
                    let width = item.attempts * 100 / maximum;
                    html! {
                        <div key={item.id.clone()} data-stats-exercise={item.id.clone()}>
                            <div class="flex justify-between gap-2 text-sm">
                                <span class="font-medium text-ink">{exercise_title(&item.id)}</span>
                                <span class="tabular-nums text-muted">{format!("{} attempts", item.attempts)}</span>
                            </div>
                            <div class="mt-1 h-2 overflow-hidden rounded-full bg-raised">
                                <div class="h-full rounded-full bg-accent/70" style={format!("width: {width}%")} />
                            </div>
                            <p class="mt-1 text-xs text-muted">{format!("{} assessed · {} correct", item.assessed, item.correct)}</p>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}

#[function_component(Items)]
fn items(props: &SnapshotProps) -> Html {
    let snapshot = &props.snapshot;
    html! {
        <div class="rounded-xl border border-line bg-surface p-4" data-stats-recorded-items="">
            <h3 class="font-semibold text-ink">{"Items with saved assessment evidence"}</h3>
            <p class="mt-1 text-sm text-muted">{format!("{} distinct capability/item pairs", snapshot.items.len())}</p>
            if snapshot.items.is_empty() {
                <p class="mt-4 text-sm text-muted">{"No item-level assessments have been recorded. Session totals do not imply item proficiency."}</p>
            } else {
                <div class="mt-4 max-h-[28rem] divide-y divide-line overflow-y-auto">
                    {for snapshot.items.iter().take(100).map(|item| html! {
                        <div key={format!("{}:{}", item.capability, item.target)} class="flex flex-wrap items-center justify-between gap-2 py-3" data-stats-assessed-target={item.target.clone()}>
                            <div class="min-w-0">
                                <p class="font-medium text-ink">{&item.target}</p>
                                <p class="text-xs text-muted">{item.capability.replace('_', " ")}</p>
                            </div>
                            <div class="text-right">
                                <p class="text-xs tabular-nums text-muted">{format!("{} observations · {} correct", item.observations, item.correct)}</p>
                                <p class="text-xs text-muted" data-stats-observed-days={item.observed_days.to_string()}>{format!("{} observed days · {} threshold days", item.observed_days, item.threshold_days)}</p>
                            </div>
                        </div>
                    })}
                </div>
            }
        </div>
    }
}

#[function_component(History)]
fn history(props: &SnapshotProps) -> Html {
    html! {
        <div class="rounded-xl border border-line bg-surface p-4" data-stats-recorded-history="">
            <h3 class="font-semibold text-ink">{"Recent Practice sessions"}</h3>
            <div class="mt-3 max-h-[30rem] divide-y divide-line overflow-y-auto">
                {for props.snapshot.rows.iter().take(50).map(|row| {
                    let exact = row.completed_at.format("%Y-%m-%d %H:%M UTC").to_string();
                    html! {
                        <div key={row.id.clone()} class="flex flex-wrap items-center justify-between gap-2 py-3" data-stats-session-id={row.id.clone()} data-stats-session-timestamp={exact.clone()}>
                            <div class="min-w-0">
                                <p class="text-sm font-medium text-ink" title={exact.clone()}>{relative_date(row.completed_at)}</p>
                                <p class="truncate text-xs text-muted" title={row.focus.clone()}>{&row.focus}</p>
                            </div>
                            <span class="text-xs tabular-nums text-muted">{format!("{} steps · {} completed · {} skipped · {} scored", row.exercises, row.completed, row.skipped, row.scored)}</span>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}
