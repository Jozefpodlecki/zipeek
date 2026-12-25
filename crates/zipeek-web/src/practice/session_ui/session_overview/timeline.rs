use yew::prelude::*;
use zipeek_application::practice::session::PracticeSession;
use zipeek_pedagogy::learning::assessment::ExerciseOutcome;
use zipeek_ui::progress::{LinearProgress, ScaledProgressFill};

pub fn session_timeline(session: &PracticeSession) -> Html {
    let finished = session
        .steps
        .iter()
        .filter(|step| step.outcome.is_some())
        .count();
    let skipped = session
        .steps
        .iter()
        .filter(|step| matches!(step.outcome, Some(ExerciseOutcome::Skipped)))
        .count();
    let completed = finished - skipped;
    let assessed = session
        .steps
        .iter()
        .filter(|step| {
            matches!(
                step.outcome,
                Some(ExerciseOutcome::Assessed(_) | ExerciseOutcome::Scored { .. })
            )
        })
        .count();
    let endless = session.session_mode.is_endless();
    let activity = if session.is_completed() {
        "Finished"
    } else {
        "In progress"
    };
    let summary =
        format!("{completed} completed, {assessed} assessed or scored, {skipped} skipped");
    let maximum = session.steps.len().max(1);
    html! {
        <div
            data-component="practice-session-progress"
            data-state={if endless { "endless" } else if session.is_completed() { "completed" } else { "in-progress" }}
            class="flex flex-col gap-2"
        >
            <p
                role="status"
                class="text-xs text-muted"
            >
                {if endless { format!("Endless practice: {summary}. {activity}.") } else { format!("{finished} of {} finished: {summary}.", session.steps.len()) }}
            </p>
            if !endless {
                <LinearProgress
                    label="Practice session progress"
                    class="h-2 overflow-hidden rounded-full bg-raised"
                    maximum={maximum.to_string()}
                    value={Some(AttrValue::from(finished.to_string()))}
                    value_text={Some(AttrValue::from(summary))}
                >
                    <ScaledProgressFill
                        fraction={finished as f64 / maximum as f64}
                        class="h-full origin-left rounded-full bg-brand-action"
                    />
                </LinearProgress>
            }
        </div>
    }
}
