use yew::prelude::*;
use yew_icons::{Icon, IconData};

use zipeek_application::practice::session::PracticeSession;

use super::status::StepStatus;

pub fn session_timeline(session: &PracticeSession) -> Html {
    let completed = session.current.min(session.steps.len());
    let endless = session.session_mode.is_endless() && !session.is_completed();
    html! {
            <div data-component="practice-session-progress" data-state={if endless { "endless" } else if session.is_completed() { "completed" } else { "in-progress" }}
                class="flex items-center gap-2" role="group" aria-label={if endless { format!("Endless practice, {completed} completed") } else { format!("{completed} of {} exercises completed", session.steps.len()) }}>
                <div class="flex min-w-0 flex-1 gap-1 overflow-x-auto">
                    {for session.steps.iter().enumerate().map(|(index, step)| {
                        let (label, _, _, fill, _) = StepStatus::for_step(step, index == session.current).presentation();
                        html! { <span key={step.id.clone()} title={format!("{}: {label}", index + 1)} class={classes!("h-2", "min-w-1", "flex-1", "shrink-0", "rounded-full", "border", "border-line/50", fill)} /> }
                    })}
                </div>
                if endless {
                    <span title="Endless practice" class="text-muted"><Icon data={IconData::LUCIDE_INFINITY} width="20px" height="20px" /></span>
                }
            </div>
    }
}
