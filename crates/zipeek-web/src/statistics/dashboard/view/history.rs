use super::super::source::activity_title;
use super::CARD;
use chrono::{DateTime, Utc};
use yew::prelude::*;
use zipeek_pedagogy::learning::{LearningEvent, LearningEventKind};

#[derive(Properties, PartialEq)]
pub struct HistoryProps {
    pub events: Vec<LearningEvent>,
}

#[function_component(HistoryTimeline)]
pub fn history_timeline(props: &HistoryProps) -> Html {
    html! { <section class={CARD} data-stats-history=""><h2 class="font-semibold">{"Learning history"}</h2><p class="mt-1 text-xs text-muted">{"Completed activities with their saved dates, outcomes and evidence."}</p>
        if props.events.is_empty() { <p class="py-8 text-center text-sm text-muted">{"No completed activities recorded in this period."}</p> }
        <div class="mt-4 divide-y divide-line">{for props.events.iter().map(|event| {
            let timestamp = DateTime::<Utc>::from_timestamp_millis(event.completed_at.utc_ms).map(|date| date.format("%d %b %Y %H:%M UTC").to_string()).unwrap_or_else(|| "Invalid timestamp".into());
            let technical = serde_json::to_string_pretty(event).unwrap_or_else(|error| format!("Evidence could not be displayed: {error}"));
            let details = match &event.activity {
                LearningEventKind::Practice { attempts } => html! { <ul class="divide-y divide-line">{for attempts.iter().map(|attempt| html! { <li key={attempt.id.0.clone()} class="flex flex-wrap justify-between gap-3 py-2 text-sm"><span>{zipeek_exercises::definition::exercise_title(&attempt.exercise_id)}</span><span class="text-muted">{outcome_label(&attempt.outcome)}</span></li> })}</ul> },
                LearningEventKind::Game(result) => html! { <p class="text-sm">{format!("{} of {} rounds correct. Game scores do not establish item recognition.", result.correct_rounds(), result.round_count())}</p> },
                LearningEventKind::StudySet(set) => html! { <p class="text-sm">{format!("{} acquired with {} items.", set.title, set.items.len())}</p> },
            };
            html! { <details key={event.id.0.clone()} data-stats-session-id={event.id.0.clone()} class="py-4">
                <summary class="cursor-pointer rounded-lg text-sm focus-visible:outline-2 focus-visible:outline-accent"><span class="font-medium">{activity_title(event)}</span><span class="mt-1 block text-xs text-muted">{format!("{} ? {}", event.completed_at.local_date, timestamp)}</span></summary>
                <div class="mt-4 space-y-3 rounded-xl bg-raised p-3">
                    if let Some(context) = &event.context { <p class="text-sm text-muted">{context}</p> }
                    {details}
                    <details class="text-xs text-muted"><summary class="cursor-pointer">{"Inspect saved evidence"}</summary><p class="mt-2 break-all">{format!("{} ? {} ? {:?}", event.id.0, event.completed_at.timezone_iana, event.source)}</p><pre class="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words">{technical}</pre></details>
                </div>
            </details> }
        })}</div>
    </section> }
}

fn outcome_label(outcome: &zipeek_pedagogy::learning::assessment::ExerciseOutcome) -> String {
    use zipeek_pedagogy::learning::assessment::ExerciseOutcome;
    match outcome {
        ExerciseOutcome::Completed => "Completed without a score".into(),
        ExerciseOutcome::Skipped => "Skipped".into(),
        ExerciseOutcome::Scored { earned, possible } => format!("{earned} / {possible}"),
        ExerciseOutcome::Assessed(assessment) => format!(
            "{:?} ? {} attempts ? {} mistakes",
            assessment.verdict, assessment.attempts, assessment.mistakes
        ),
    }
}
