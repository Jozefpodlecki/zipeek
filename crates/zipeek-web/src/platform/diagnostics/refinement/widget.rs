use super::{activity::*, controller::WorkerView, summary::QueueProgress};
use gloo::timers::callback::Interval;
use js_sys::Date;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::QueueStatus;
use zipeek_ui::{
    attributes::DataAttributes,
    button::IconButton,
    display::duration_label,
};

const CONTROL: &str = "grid size-9 max-sm:size-12 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent";

#[derive(Properties, PartialEq)]
pub struct RefinementProgressWidgetProps {
    pub view: WorkerView,
    pub queue: Option<QueueStatus>,
    pub queue_stale: bool,
    pub minimized: bool,
    pub live: bool,
    pub on_open: Callback<MouseEvent>,
    pub on_stop: Callback<MouseEvent>,
    pub on_minimize: Callback<MouseEvent>,
    pub on_dismiss: Callback<MouseEvent>,
}

#[function_component(RefinementProgressWidget)]
pub fn refinement_progress_widget(props: &RefinementProgressWidgetProps) -> Html {
    let phase = props.view.display_phase();
    let stale = props.view.poll_error.is_some();
    let worker = props.view.displayed_status().filter(|_| !stale);
    let clock = use_state_eq(|| Date::now() as u64);
    {
        let clock = clock.clone();
        use_effect_with(props.live && !props.minimized && !stale, move |running| {
            clock.set(Date::now() as u64);
            let interval = (*running).then(|| {
                Interval::new(1_000, move || clock.set(Date::now() as u64))
            });
            move || drop(interval)
        });
    }
    let elapsed = worker.and_then(|worker| {
        worker.started_at_ms.map(|started| {
            worker.ended_at_ms.unwrap_or(*clock).saturating_sub(started)
        })
    });
    let throughput = worker.zip(elapsed).and_then(|(worker, elapsed)| {
        (elapsed > 0).then(|| worker.completed as f64 * 60_000.0 / elapsed as f64)
    });
    let progress = props
        .queue
        .as_ref()
        .filter(|queue| queue.available && queue.initialized && !props.queue_stale)
        .map(QueueProgress::from_queue);
    let stage = worker
        .and_then(|worker| worker.execution_phase.as_deref())
        .map(stage_label);
    let toggle_label = if props.minimized {
        "Expand refinement progress"
    } else {
        "Minimize refinement progress"
    };
    let toggle_icon = if props.minimized {
        IconData::LUCIDE_CHEVRON_DOWN
    } else {
        IconData::LUCIDE_CHEVRON_UP
    };

    html! {
        <aside
            data-refinement-progress=""
            data-refinement-widget-phase={phase.label()}
            data-minimized={props.minimized.to_string()}
            aria-label="Dictionary refinement progress"
            class="fixed right-4 top-[calc(var(--topbar-height)+0.75rem)] z-[100] w-[min(24rem,calc(100vw-2rem))] rounded-xl border border-line bg-canvas p-3 shadow-xl max-sm:right-2 max-sm:w-[calc(100vw-1rem)]"
        >
            <div class="flex items-center gap-2">
                <div class="grid size-9 shrink-0 place-items-center rounded-lg bg-accent-soft text-ink max-sm:hidden">
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="18px"
                        height="18px"
                    />
                </div>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-semibold text-ink">
                        {"Dictionary refinement"}
                    </p>
                    <div class="flex items-center gap-1.5 text-xs text-muted">
                        <PhaseIndicator
                            {phase}
                            compact={true}
                        />
                        <span>{phase.label()}</span>
                    </div>
                </div>
                <IconButton
                    class={CONTROL}
                    icon={IconData::LUCIDE_FILE_TEXT}
                    label="View refinement execution report"
                    title="View execution report"
                    on_click={props.on_open.clone()}
                    data={DataAttributes::default().with("data-refinement-widget-report", "")}
                />
                <IconButton
                    class={CONTROL}
                    icon={toggle_icon}
                    label={toggle_label}
                    title={toggle_label}
                    expanded={(!props.minimized).to_string()}
                    controls="refinement-widget-details"
                    on_click={props.on_minimize.clone()}
                    data={DataAttributes::default().with("data-refinement-widget-toggle", "")}
                />
                if props.live {
                    <IconButton
                        class={CONTROL}
                        icon={IconData::LUCIDE_SQUARE}
                        icon_class="text-danger"
                        label="Stop refinement"
                        title="Stop refinement"
                        disabled={!props.view.can_stop()}
                        on_click={props.on_stop.clone()}
                        data={DataAttributes::default().with("data-refinement-widget-stop", "")}
                    />
                } else {
                    <IconButton
                        class={CONTROL}
                        icon={IconData::LUCIDE_X}
                        label="Dismiss refinement progress"
                        title="Dismiss"
                        on_click={props.on_dismiss.clone()}
                        data={DataAttributes::default().with("data-refinement-widget-dismiss", "")}
                    />
                }
            </div>
            <div
                id="refinement-widget-details"
                hidden={props.minimized}
                class="mt-2 space-y-2"
            >
                if let Some(error) = &props.view.command_error {
                    <p
                        class="truncate text-xs text-danger"
                        title={error.clone()}
                    >
                        {"Worker command failed"}
                    </p>
                }
                if let Some(worker) = worker {
                    if props.live {
                        <div class="flex items-baseline gap-2">
                            if let Some(headword) = &worker.headword {
                                <span class="shrink-0 text-sm font-medium">
                                    {headword}
                                </span>
                            }
                            if let Some(stage) = stage.as_ref() {
                                <span
                                    class="min-w-0 truncate text-xs text-muted"
                                    title={stage.clone()}
                                >
                                    {stage}
                                </span>
                            }
                        </div>
                    }
                    <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 text-xs tabular-nums text-muted">
                        <span title="Completed this run">
                            {format!("{} completed", worker.completed)}
                        </span>
                        if worker.failed > 0 {
                            <span
                                class="text-danger"
                                title="Failed attempts this run"
                            >
                                {format!("{} failed", worker.failed)}
                            </span>
                        }
                        if let Some(rate) = throughput {
                            <span title="Completed per minute">
                                {format!("{rate:.2}/min")}
                            </span>
                        }
                        if let Some(elapsed) = elapsed {
                            <span title="Run elapsed">{duration_label(elapsed)}</span>
                        }
                    </div>
                }
                if let Some(progress) = progress {
                    {progress.compact_view()}
                }
            </div>
        </aside>
    }
}
