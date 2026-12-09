use yew::prelude::*;

use zipeek_application::practice::session::PracticeSession;

use super::tile::exercise_card;
use super::timeline::session_timeline;

pub fn session_overview(session: &PracticeSession) -> Html {
    html! {
        <>
            {session_timeline(session)}
            <ol data-practice-session-overview="" class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,12rem),1fr))] gap-2 sm:gap-3">
                {for session.steps.iter().enumerate().map(|(index, step)| exercise_card(step, index == session.current))}
            </ol>
        </>
    }
}
