use super::job_state::{JobStateIndicator, PRIMARY_STATES};
use yew::{Html, Properties, function_component, html};
use zipeek_db::refinement::QueueStatus;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub queue: Option<QueueStatus>,
    pub stale: bool,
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
    let queue = props.queue.as_ref();
    let initialized = queue.is_some_and(|queue| queue.initialized && queue.available);
    let mut states: Vec<&str> = PRIMARY_STATES.to_vec();
    if let Some(queue) = queue {
        states.extend(queue.states.iter().map(|item| item.state.as_str()).filter(|state| !PRIMARY_STATES.contains(state)));
    }
    html! {
        <section aria-label="Persistent dictionary refinement queue totals" data-refinement-summary=""
            class="space-y-2 rounded-xl border border-line px-3 py-2">
            <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-muted">
                <span class="font-medium">{"Queue totals"}</span>
                if props.stale {
                    <span role="status" class="text-warning">{"Last known totals · refresh unavailable"}</span>
                }
            </div>
            if let Some(queue) = queue.filter(|_| initialized) {
                <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
                    {for states.into_iter().map(|state| {
                        let count: u64 = queue.states.iter().filter(|item| item.state == state).map(|item| item.count).sum();
                        html! {
                            <div class="inline-flex items-center gap-2" data-refinement-count={state.to_owned()}>
                                <JobStateIndicator state={state.to_owned()} with_label=true />
                                <span class="text-sm font-semibold tabular-nums">{grouped_count(count)}</span>
                            </div>
                        }
                    })}
                </div>
                if queue.states.iter().any(|item| item.state == "blocked" && item.count > 0) {
                    <p class="text-xs text-muted">{"Blocked source records await source reconciliation or entry creation support. They are not scheduled for inference."}</p>
                }
            } else {
                <p role="status" class="text-sm text-muted">{if props.stale { "Queue status unavailable" } else if queue.is_some_and(|queue| !queue.available) { "Dictionary queue unavailable" } else if queue.is_some() { "Queue not initialized" } else { "Checking queue…" }}</p>
            }
            if let Some(notice) = queue.and_then(|queue| queue.notice.as_ref()) {
                <p class="text-xs text-muted">{notice}</p>
            }
        </section>
    }
}
