use super::history::HistoryReport;
use crate::app::Route;
use crate::platform::browser::use_clipboard;
use crate::platform::performance_clock::use_performance_clock;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use crate::simulator::task::*;
use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_simulator::ScenarioConfiguration;
use zipeek_ui::button::*;
use zipeek_ui::display::*;
use zipeek_ui::progress::*;
use zipeek_ui::typography::Typography;

use super::super::run_log::RunLog;
use super::{ReportTaskProps, outcomes::ActivityBreakdown, performance::Performance};

#[derive(Properties, PartialEq)]
pub struct ExecutionReportProps {
    pub task: SimulatorTaskState,
    pub configuration: ScenarioConfiguration,
}

pub fn report_state_icon(task: &SimulatorTaskState) -> Html {
    let (icon, color, label) = match task.phase {
        TaskPhase::Complete => (IconData::LUCIDE_CHECK_CIRCLE, "text-accent", "Completed"),
        TaskPhase::Failed => (IconData::LUCIDE_ALERT_TRIANGLE, "text-danger", "Failed"),
        TaskPhase::Stopped => (IconData::LUCIDE_SQUARE, "text-muted", "Stopped"),
        TaskPhase::Stopping => (IconData::LUCIDE_SQUARE, "text-muted", "Stopping"),
        TaskPhase::Running => (IconData::LUCIDE_ACTIVITY, "text-accent", "Running"),
        TaskPhase::Idle => (IconData::LUCIDE_FILE_TEXT, "text-muted", "Ready"),
    };
    html! {
        <span
            class={color}
            title={label}
            role="img"
            aria-label={label}
        >
            <Icon
                data={icon}
                width="17px"
                height="17px"
            />
        </span>
    }
}

pub fn report_stop_action(task: &SimulatorTaskState, onclick: Callback<MouseEvent>) -> Html {
    if !task.running() {
        return Html::default();
    }
    html! {
        <IconButton
            on_click={onclick}
            disabled={task.phase == TaskPhase::Stopping}
            title="Stop simulation"
            label="Stop simulation"
            class="grid size-10 place-items-center rounded-md text-danger cursor-theme-pointer hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
            icon={IconData::LUCIDE_SQUARE}
            width="17px"
            height="17px"
        />
    }
}

#[function_component(ExecutionReport)]
pub fn execution_report(props: &ExecutionReportProps) -> Html {
    let selected = use_state_eq(|| None::<ReportTab>);
    let task = &props.task;
    let tab = (*selected)
        .filter(|tab| tab.available(task))
        .unwrap_or(if task.error.is_some() {
            ReportTab::Diagnostics
        } else {
            ReportTab::Overview
        });
    html! {
        <div
            class="flex min-h-0 flex-1 flex-col"
            data-simulator-execution=""
            data-simulator-stage={task.stage.label()}
        >
            <div class="shrink-0 space-y-2 bg-canvas px-4 pt-3">
                <ExecutionProgress task={task.clone()} />
                <nav
                    aria-label="Report sections"
                    class="flex flex-wrap gap-1 border-b border-line"
                >
                    {for ReportTab::ALL.into_iter().map(|item| {
                        let selected = selected.clone();
                        let onclick = Callback::from(move |_: MouseEvent| selected.set(Some(item)));
                        let available = item.available(task);
                        html! {
                            <span title={if available { item.label() } else { "Available when scenario report is ready and execution has ended" }}>
                            <Button
                                on_click={onclick}
                                disabled={!available}
                                pressed={(tab == item).to_string()}
                                class={classes!("inline-flex", "items-center", "gap-2", "border-b-2", "px-3", "py-2", "text-sm", "cursor-theme-pointer", "disabled:opacity-40", "focus-visible:outline-2", "focus-visible:outline-accent", if tab == item { classes!("border-accent", "text-accent") } else { classes!("border-transparent", "text-muted") })}
                            >
                                <Icon
                                    data={item.icon()}
                                    width="16px"
                                    height="16px"
                                />
                                {item.label()}
                            </Button>
                            </span>
                        }
                    })}
                </nav>
            </div>
            <div
                class="min-h-0 flex-1 space-y-3 overflow-y-auto overscroll-contain p-4"
                key={tab.label()}
            >
            {match tab {
                ReportTab::Overview => html! {<Overview task={task.clone()} />},
                ReportTab::Learning => html! {<HistoryReport scenario={task.scenario.clone()} />},
                ReportTab::Exercises | ReportTab::Games => html! {
                    <ActivityBreakdown
                        task={task.clone()}
                        games={tab == ReportTab::Games}
                    />
                },
                ReportTab::Performance => html! {<Performance task={task.clone()} />},
                ReportTab::Diagnostics => html! {
                    <ExecutionDetails
                        task={task.clone()}
                        configuration={props.configuration}
                    />
                },
            }}
            </div>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReportTab {
    Overview,
    Learning,
    Exercises,
    Games,
    Performance,
    Diagnostics,
}

impl ReportTab {
    const ALL: [Self; 6] = [
        Self::Overview,
        Self::Learning,
        Self::Exercises,
        Self::Games,
        Self::Performance,
        Self::Diagnostics,
    ];

    fn available(self, task: &SimulatorTaskState) -> bool {
        match self {
            Self::Learning | Self::Exercises | Self::Games => {
                !task.running() && task.scenario.is_some() && task.report.is_some()
            }
            _ => true,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Learning => "Learning",
            Self::Exercises => "Exercises",
            Self::Games => "Games",
            Self::Performance => "Performance",
            Self::Diagnostics => "Diagnostics",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Overview => IconData::LUCIDE_LIST,
            Self::Learning => IconData::LUCIDE_GRADUATION_CAP,
            Self::Exercises => IconData::LUCIDE_BOOK_OPEN,
            Self::Games => IconData::LUCIDE_GAMEPAD_2,
            Self::Performance => IconData::LUCIDE_ACTIVITY,
            Self::Diagnostics => IconData::LUCIDE_TERMINAL,
        }
    }
}

#[function_component(Overview)]
fn overview(props: &ReportTaskProps) -> Html {
    let task = &props.task;
    let summary = task.recording_summary.unwrap_or_default();
    let generated = task.report.as_ref().map(|report| report.practice_sessions);
    let games = task.scenario.as_ref().map(|scenario| scenario.game_visits);
    html! {
        <>
            if task.phase == TaskPhase::Complete && task.mode == RunMode::Preview {
                <p class={Typography::BodyMuted.class()}>
                    {"Preview only. Saved learning history is unchanged."}
                </p>
            } else if task.storage_phase == StoragePhase::Interrupted {
                <p class={Typography::BodyMuted.class()}>{task.storage_message()}</p>
            }
            <DataTable style={TableStyle::Standard}>
                <caption class="sr-only">
                    {"Generated and committed parent records"}
                </caption>
                <thead class="text-muted">
                    <tr>
                        <th scope="col">
                            {"Record"}
                        </th>
                        <th
                            scope="col"
                            class="text-right"
                        >
                            {"Generated"}
                        </th>
                        <th
                            scope="col"
                            class="text-right"
                        >
                            {"Committed"}
                        </th>
                    </tr>
                </thead>
                <tbody>{for [("Practice sessions", generated, summary.practice_records), ("Game completions", games, summary.game_records), ("Study sets", None, summary.study_set_records)].into_iter().map(|(label, generated, committed)| html! {
                    <tr class="border-t border-line">
                        <th
                            scope="row"
                            class="py-2 font-normal"
                        >
                            {label}
                        </th>
                        <td class="text-right tabular-nums">
                            {generated.map_or_else(|| "—".into(), |count| count.to_string())}
                        </td>
                        <td class="text-right tabular-nums">
                            {committed}
                        </td>
                    </tr>
                })}</tbody>
            </DataTable>
            if task.storage_phase == StoragePhase::Committed {
                <Link<Route> to={Route::Stats} classes="inline-flex items-center gap-2 text-sm underline focus-visible:outline-2 focus-visible:outline-accent">{"Open statistics"}</Link<Route>>
            }
        </>
    }
}

#[function_component(ExecutionDetails)]
fn execution_details(props: &ExecutionReportProps) -> Html {
    let task = &props.task;
    let clipboard = use_clipboard();
    let notifications = use_notification_service();
    let on_copy = {
        let report = task.failure_report();
        Callback::from(move |_: MouseEvent| {
            if let Some(report) = report.clone() {
                let clipboard = clipboard.clone();
                let notifications = notifications.clone();
                spawn_local(async move {
                    match clipboard.write_nonempty_text(&report).await {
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
        <div class="space-y-3">
            if let Some(error) = &task.error {
                <section
                    data-simulator-error=""
                    class="space-y-2 rounded-lg border border-line bg-raised p-3"
                    role="alert"
                >
                    <div class="flex items-center gap-2 text-sm font-semibold">
                        <Icon
                            data={IconData::LUCIDE_INFO}
                            width="18px"
                            height="18px"
                        />
                        {"Execution failed"}
                    </div>
                    <p class="break-all text-xs tabular-nums text-muted">
                        {error.code()}
                    </p>
                    <p
                        class={Typography::BodyMuted.class()}
                        data-simulator-storage-status=""
                    >
                        {task.storage_message()}
                    </p>
                    <details
                        open={true}
                        class="space-y-2"
                    >
                        <summary class="cursor-theme-pointer text-sm font-medium">
                            {"Technical details"}
                        </summary>
                        <p class="max-h-48 overflow-y-auto whitespace-pre-wrap break-words text-xs">
                            {error.to_string()}
                        </p>
                    </details>
                    <IconButton
                        on_click={on_copy}
                        label="Copy report"
                        title="Copy report"
                        class="grid size-9 place-items-center rounded-md border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        icon={IconData::LUCIDE_COPY}
                        width="16px"
                        height="16px"
                    />
                </section>
            }
            if task.phase != TaskPhase::Idle {
                if task.error.is_none() && task.storage_phase == StoragePhase::Interrupted {
                    <p
                        class="border-t border-line pt-3 text-sm"
                        data-simulator-storage-status=""
                    >
                        {task.storage_message()}
                    </p>
                }
                <details
                    data-simulator-run-identity=""
                    class="border-t border-line pt-2 text-sm"
                >
                    <summary class="cursor-theme-pointer font-medium">
                        {"Run configuration"}
                    </summary>
                    <dl class="mt-2 grid grid-cols-2 gap-2 text-sm">
                        <dt class="text-muted">
                            {"Seed"}
                        </dt>
                        <dd class="break-all">
                            {props.configuration.seed}
                        </dd>
                        <dt class="text-muted">{"End"}</dt><dd>{end_at}</dd>
                        <dt class="text-muted">
                            {"Duration (months)"}
                        </dt>
                        <dd>
                            {props.configuration.months}
                        </dd>
                        <dt class="text-muted">
                            {"Vocabulary"}
                        </dt>
                        <dd>
                            {props.configuration.vocabulary_items}
                        </dd>
                        <dt class="text-muted">
                            {"Hanzi"}
                        </dt>
                        <dd>
                            {props.configuration.hanzi_items}
                        </dd>
                        <dt class="text-muted">
                            {"Radicals"}
                        </dt>
                        <dd>
                            {props.configuration.radical_items}
                        </dd>
                        <dt class="text-muted">
                            {"Grammar"}
                        </dt>
                        <dd>
                            {props.configuration.grammar_items}
                        </dd>
                        <dt class="text-muted">
                            {"Session spacing"}
                        </dt>
                        <dd>
                            {format!("{} hours", props.configuration.session_spacing_hours)}
                        </dd>
                        <dt class="text-muted">
                            {"Practice duration"}
                        </dt>
                        <dd>
                            {format!("{} minutes", props.configuration.practice_duration_minutes)}
                        </dd>
                        <dt class="text-muted">
                            {"Revision interval"}
                        </dt>
                        <dd>
                            {format!("{}–{} days", props.configuration.revisit_min_days, props.configuration.revisit_max_days)}
                        </dd>
                        <dt class="text-muted">
                            {"Repeated practice"}
                        </dt>
                        <dd>
                            {if props.configuration.repeated_practice { "Enabled" } else { "Disabled" }}
                        </dd>
                    </dl>
                </details>
            }
            if !task.milestones.is_empty() {
                <RunLog milestones={task.milestones.clone()} />
            }
        </div>
    }
}

#[function_component(ExecutionProgress)]
fn execution_progress(props: &ReportTaskProps) -> Html {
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
    let elapsed = task.elapsed_ms.saturating_add(delta);
    let stage_elapsed = |stage| {
        task.timings
            .iter()
            .find(|timing| timing.stage == stage)
            .map_or(0, |timing| timing.elapsed_ms)
            .saturating_add(if task.stage == stage { delta } else { 0 })
    };
    let committed = task.recording_summary.map_or(0, |summary| summary.total());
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
        TaskPhase::Complete if task.mode == RunMode::Preview => {
            "Generated scenario · history unchanged"
        }
        TaskPhase::Complete => "Simulation complete",
        TaskPhase::Failed => "Simulation failed",
        TaskPhase::Stopped => "Simulation stopped",
    };
    let show_progress = task.phase != TaskPhase::Idle;
    let (completed, total) = task.batch_statements.unwrap_or((0, 0));
    let work_label = task.batch_work_label(completed, total);
    let batch_fraction = completed as f64 / total.max(1) as f64;
    let activity = if task.phase == TaskPhase::Stopping {
        "Stopping after current operation".to_owned()
    } else if task.detail.is_empty() {
        task.stage.label().to_owned()
    } else {
        format!("{} · {}", task.stage.label(), task.detail)
    };
    let fill = classes!(
        "h-full",
        "w-full",
        "origin-left",
        "transition-transform",
        "duration-300",
        "ease-linear",
        "motion-reduce:transition-none",
        if task.phase == TaskPhase::Failed {
            classes!("bg-current", "text-danger")
        } else {
            classes!("bg-accent")
        }
    );
    html! {
        <div
            class="space-y-2 bg-canvas"
            data-simulator-live-progress=""
        >
            <span
                class="sr-only"
                role="status"
            >{label}</span>
            if show_progress {
                <div
                    class="space-y-1.5"
                    data-simulator-combined-progress=""
                >
                    <LinearProgress
                        key={task.run_id().to_string()}
                        class="relative h-7 overflow-hidden rounded-md border border-line bg-raised"
                        label="Simulation progress"
                        maximum="100"
                        value={task.progress.to_string()}
                        value_text={format!("{label} · {}%", task.progress)}
                        title={format!("{label} · {}%", task.progress)}
                    >
                        <ScaledProgressFill
                            class={fill}
                            fraction={task.progress as f64 / 100.0}
                        />
                        <div
                            class="pointer-events-none absolute inset-0 grid place-items-center"
                            aria-hidden="true"
                        >
                            <span class="rounded-sm bg-canvas px-2 text-xs font-semibold tabular-nums text-ink">
                                {format!("{}%", task.progress)}
                            </span>
                        </div>
                    </LinearProgress>
                    if task.running() {
                        <div class="flex flex-wrap items-center justify-between gap-x-2 text-xs text-muted">
                            <span>{activity}</span>
                            if total > 0 { <span class="tabular-nums">{work_label.clone()}</span> }
                        </div>
                        if total > 0 {
                            <LinearProgress
                                key={task.batch_work_label(0, 1)}
                                class="h-1.5 overflow-hidden rounded-full bg-raised"
                                label="Current batch work units"
                                maximum={total.to_string()}
                                value={completed.to_string()}
                                value_text={work_label.clone()}
                                title={work_label}
                            >
                                <ScaledProgressFill
                                    class="h-full w-full origin-left bg-accent/70 transition-transform duration-300 ease-linear motion-reduce:transition-none"
                                    fraction={batch_fraction}
                                />
                            </LinearProgress>
                        }
                    }
                </div>
            }
            if task.phase != TaskPhase::Idle {
                <div class="grid grid-cols-3 gap-2">
                    {for [("Elapsed", format!("{:02}:{:02}", elapsed / 60_000, elapsed / 1000 % 60), "elapsed"), ("Committed records", committed.to_string(), "committed"), ("Recording rate/s", throughput, "throughput")].into_iter().map(|(label, value, metric)| html! {
                        <div
                            class="min-w-0 rounded-lg border border-line bg-raised p-3"
                            data-simulator-metric={metric}
                        >
                            <p class={Typography::Caption.class()}>
                                {label}
                            </p>
                            <p class="text-lg font-semibold tabular-nums md:text-xl">
                                {value}
                            </p>
                        </div>
                    })}
                </div>
            }
        </div>
    }
}
