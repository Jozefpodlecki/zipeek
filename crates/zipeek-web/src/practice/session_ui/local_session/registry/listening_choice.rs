use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_ui::listening_session::{PreparedListening, ResumableListeningChoice};

use super::ExerciseRenderContext;

pub fn render(context: &ExerciseRenderContext<'_>, prepared: Rc<PreparedListening>) -> Html {
    html! {
        <ResumableListeningChoice
            key={context.step.id.clone()}
            {prepared}
            on_assessed={context.assessment_callback()}
        />
    }
}
