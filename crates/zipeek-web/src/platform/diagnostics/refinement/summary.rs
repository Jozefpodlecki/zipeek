use super::job_state::*;
use yew::prelude::*;
use zipeek_db::refinement::*;
use zipeek_ui::progress::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub queue: Option<QueueStatus>,
    pub stale: bool,
    pub layout: QueueSummaryLayout,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QueueSummaryLayout {
    Header,
    Report,
}

pub fn remaining_jobs(queue: &QueueStatus, stage: RefinementCapability) -> Option<u64> {
    let states = &queue.capability_states.iter().find(|item| item.capability == stage)?.states;
    Some(states.iter()
        .filter(|state| {
            matches!(state.state.as_str(), "pending" | "running" | "retry_scheduled")
        })
        .map(|state| state.count)
        .sum())
}

pub struct QueueProgress {
    completed: u64,
    total: u64,
}

impl QueueProgress {
    pub fn from_queue(queue: &QueueStatus) -> Self {
        Self {
            completed: queue
                .states
                .iter()
                .filter(|state| state.state == "completed")
                .map(|state| state.count)
                .sum(),
            total: queue.states.iter().map(|state| state.count).sum(),
        }
    }

    fn bar(&self) -> Html {
        if self.total == 0 {
            return Html::default();
        }
        html! {
            <LinearProgress
                class="h-1.5 overflow-hidden rounded-full bg-raised"
                label="Completed queue records"
                value={self.completed.to_string()}
                maximum={self.total.to_string()}
            >
                <ScaledProgressFill
                    class="h-full w-full origin-left rounded-full bg-accent transition-transform duration-300 ease-linear motion-reduce:transition-none"
                    fraction={self.completed as f64 / self.total as f64}
                />
            </LinearProgress>
        }
    }

    fn count_label(&self) -> String {
        format!(
            "{} / {}",
            grouped_count(self.completed),
            grouped_count(self.total)
        )
    }

    pub fn compact_view(&self) -> Html {
        html! {
            <div
                class="space-y-1"
                data-refinement-widget-queue-progress=""
            >
                {self.bar()}
                <div class="flex items-center justify-between gap-2 text-xs text-muted">
                    <span>{"Queue completed"}</span>
                    <span class="tabular-nums">{self.count_label()}</span>
                </div>
            </div>
        }
    }

    fn view(&self) -> Html {
        html! {
            <div
                class="space-y-2 pb-2"
                data-refinement-queue-progress=""
            >
                <div class="flex flex-wrap items-baseline justify-between gap-2">
                    <span class="text-sm font-medium">{"Completed queue records"}</span>
                    <span class="text-lg font-semibold tabular-nums">
                        {self.count_label()}
                    </span>
                </div>
                {self.bar()}
            </div>
        }
    }

}

fn grouped_count(count: u64) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

#[function_component(QueueSummary)]
pub fn queue_summary(props: &Props) -> Html {
    let report = props.layout == QueueSummaryLayout::Report;
    let queue = props.queue.as_ref();
    let initialized = queue.is_some_and(|queue| queue.initialized && queue.available);
    let mut states: Vec<&str> = PRIMARY_STATES.to_vec();
    if let Some(queue) = queue {
        states.extend(queue.states.iter().map(|item| item.state.as_str()).filter(|state| !PRIMARY_STATES.contains(state)));
    }
    html! {
        <section
            aria-label="Persistent dictionary refinement queue totals"
            data-refinement-summary=""
            class={if report { "min-w-0 space-y-2 rounded-xl border border-line px-3 py-2" } else { "min-w-0 flex-1 basis-80 space-y-2" }}
        >
            if report || props.stale {
                <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-muted">
                    if report {
                        <span class="font-medium">{"Queue totals"}</span>
                    }
                    if props.stale {
                        <span
                            role="status"
                            class="text-warning"
                        >
                            {"Last known totals · refresh unavailable"}
                        </span>
                    }
                </div>
            }
            if let Some(queue) = queue.filter(|_| initialized) {
                if report {
                    {QueueProgress::from_queue(queue).view()}
                    if let Some(coverage) = &queue.visual_coverage {
                        <p
                            class="text-xs text-muted"
                            data-refinement-visual-coverage=""
                        >
                            {format!("Visual assessments: {} missing · {} current pending · {} current reviewed · {} stale ({} reviewed) · {} current representable · {} current non-representable · {} reviewed depiction links",
                                grouped_count(coverage.missing),grouped_count(coverage.current_pending),grouped_count(coverage.current_reviewed),
                                grouped_count(coverage.stale),grouped_count(coverage.stale_reviewed),grouped_count(coverage.current_representable),
                                grouped_count(coverage.current_not_representable),grouped_count(coverage.reviewed_representation_links))}
                        </p>
                    }
                }
                <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
                    {for states.into_iter().map(|state| {
                        let count: u64 = queue.states.iter().filter(|item| item.state == state).map(|item| item.count).sum();
                        html! {
                            <div
                                class="inline-flex items-center gap-2"
                                data-refinement-count={state.to_owned()}
                            >
                                <JobStateIndicator state={state.to_owned()} with_label=true />
                                <span class="text-sm font-semibold tabular-nums">
                                    {grouped_count(count)}
                                </span>
                            </div>
                        }
                    })}
                </div>
                if report && queue.capability_states.len() > 1 {
                    <div
                        class="grid gap-2 border-t border-line pt-2 sm:grid-cols-2"
                        aria-label="Queue totals by capability"
                    >
                        {for queue.capability_states.iter().map(|item| html! {
                            <div class="min-w-0">
                                <p class="text-xs font-medium">
                                    {item.capability.label()}
                                </p>
                                <div class="flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted">
                                    {for item.states.iter().map(|state| html! {
                                        <span class="tabular-nums">
                                            {format!("{} {}", grouped_count(state.count), state_label(&state.state))}
                                        </span>
                                    })}
                                </div>
                            </div>
                        })}
                    </div>
                }
                if let Some(coverage) = queue.difficulty_coverage.as_ref().filter(|_| report) {
                    <div
                        class="min-w-0 space-y-1 border-t border-line pt-2"
                        data-refinement-difficulty-coverage=""
                    >
                        <p class="text-xs font-medium">
                            {"Vocabulary difficulty coverage · entries and senses"}
                        </p>
                        <div class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted">
                            {for [("Current pending review", coverage.current_pending), ("Current reviewed", coverage.current_reviewed), ("Stale or unbound", coverage.stale_or_unbound), ("Missing", coverage.missing)].into_iter().map(|(label, count)| html! {
                                <span class="tabular-nums">
                                    {format!("{label}: {}", grouped_count(count))}
                                </span>
                            })}
                        </div>
                        <p class="text-xs text-muted tabular-nums">
                            {format!("Sense visual scores: {} / {} current, {} reviewed", grouped_count(coverage.current_sense_visual), grouped_count(coverage.sense_targets), grouped_count(coverage.reviewed_sense_visual))}
                        </p>
                    </div>
                }
            } else {
                <p
                    role="status"
                    class="text-sm text-muted"
                >
                    {if props.stale { "Queue status unavailable" } else if queue.is_some_and(|queue| !queue.available) { "Dictionary queue unavailable" } else if queue.is_some() { "Queue not initialized" } else { "Checking queue…" }}
                </p>
            }
            if let Some(notice) = queue.and_then(|queue| queue.notice.as_ref()) {
                <p class="text-xs text-muted">{notice}</p>
            }
        </section>
    }
}
