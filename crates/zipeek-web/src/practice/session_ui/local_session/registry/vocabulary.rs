use zipeek_exercises::vocabulary_round::PreparedVocabulary;
use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_ui::vocabulary_exercises::{
    VocabularyExercisePage,
};

use super::ExerciseRenderContext;

pub fn render(context: &ExerciseRenderContext<'_>, exercise: Rc<PreparedVocabulary>) -> Html {
    html! {
        <VocabularyExercisePage
            key={context.step.id.clone()}
            {exercise}
            on_assessed={context.assessment_callback()}
            on_review_change={context.on_hanzi_ready_change.clone()}
        />
    }
}
