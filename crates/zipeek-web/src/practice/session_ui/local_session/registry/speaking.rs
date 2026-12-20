use std::rc::Rc;
use yew::prelude::*;

use crate::practice::session_ui::speaking_session::{PreparedSpeaking, SpeakingRound};
use super::ExerciseRenderContext;

pub fn render(context: &ExerciseRenderContext<'_>, exercise: Rc<PreparedSpeaking>) -> Html {
    html! {
        <SpeakingRound
            key={context.step.id.clone()}
            {exercise}
            on_completed={context.completed_callback()}
        />
    }
}
