use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::practice::components::descriptor::descriptor;
use zipeek_application::practice::session::*;
use zipeek_pedagogy::learning::assessment::ExerciseOutcome;

use super::status::StepStatus;

fn metric(icon: IconData, label: &str, value: String) -> Html {
    html! {
        <span
            class="inline-flex items-center gap-1.5 text-sm tabular-nums"
            title={format!("{label}: {value}")}
        >
            <Icon
                data={icon}
                width="16px"
                height="16px"
                class="text-muted"
            />
            <span class="sr-only">{format!("{label}: ")}</span>
            {value}
        </span>
    }
}

pub fn exercise_card(step: &PracticeStep, current: bool) -> Html {
    let status = StepStatus::for_step(step, current);
    let (label, icon, color, _, state) = status.presentation();
    let entry = descriptor(&step.exercise_id);
    let name = entry.map_or(step.exercise_id.as_str(), |entry| entry.title);
    let exercise_icon = entry.map_or(IconData::LUCIDE_BOOK_OPEN, |entry| entry.icon);
    let duration =
        step.started_at
            .as_ref()
            .zip(step.finished_at.as_ref())
            .map(|(start, finish)| {
                let seconds = finish.signed_duration_since(*start).num_seconds().max(0);
                if seconds >= 60 {
                    format!("{}m {:02}s", seconds / 60, seconds % 60)
                } else {
                    format!("{seconds}s")
                }
            });
    html! {
        <li
            key={step.id.clone()}
            data-practice-overview-exercise={step.exercise_id.clone()}
            data-state={state}
            aria-current={current.then_some("step")}
            class={classes!("flex", "min-w-0", "min-h-24", "flex-col", "gap-2", "rounded-xl", "border", "p-3", current.then_some("border-brand-action"), current.then_some("ring-1"), current.then_some("ring-brand-action"), current.then_some("bg-accent-soft"), (!current).then_some("border-line"), (!current).then_some("bg-surface/95"))}
        >
            <div class="flex items-center gap-2">
                <Icon
                    data={exercise_icon}
                    width="24px"
                    height="24px"
                    class="shrink-0 text-ink"
                />
                <h2 class="min-w-0 flex-1 break-words text-sm font-semibold text-ink">{name}</h2>
                <span
                    class={color}
                    title={label}
                >
                    <Icon
                        data={icon}
                        width="17px"
                        height="17px"
                    />
                    <span class="sr-only">{label}</span>
                </span>
            </div>
            if step.outcome.is_some() || duration.is_some() {
                <div class="flex flex-wrap items-center justify-center gap-x-3 gap-y-1">
                    if let Some(duration) = duration {
                        {metric(IconData::LUCIDE_CLOCK, "Duration", duration)}
                    }
                    {match &step.outcome {
                        Some(ExerciseOutcome::Assessed(assessment)) => html! {
                            <>
                                {metric(IconData::LUCIDE_ROTATE_CCW, "Attempts", assessment.attempts.to_string())}
                                {metric(IconData::LUCIDE_X, "Mistakes", assessment.mistakes.to_string())}
                                if assessment.hints > 0 { {metric(IconData::LUCIDE_INFO, "Hints", assessment.hints.to_string())} }
                                if assessment.assisted { <span title="Assistance used" class="text-muted"><Icon data={IconData::LUCIDE_INFO} width="16px" /><span class="sr-only">{"Assistance used"}</span></span> }
                            </>
                        },
                        Some(ExerciseOutcome::Scored { earned, possible }) => metric(IconData::LUCIDE_CHECK, "Score", format!("{earned}/{possible}")),
                        _ => Html::default(),
                    }}
                </div>
            }
            {match &step.readiness {
                ExerciseReadiness::Unavailable(reason) if step.outcome.is_none() => html! {
                    <p class="break-words text-xs text-practice-incorrect">
                        {reason}
                    </p>
                },
                ExerciseReadiness::Failed(error) if step.outcome.is_none() => html! {
                    <p class="break-words text-xs text-practice-incorrect">
                        {error.to_string()}
                    </p>
                },
                _ => Html::default(),
            }}
        </li>
    }
}
