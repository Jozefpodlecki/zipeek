use std::collections::HashMap;

use yew::prelude::*;

use crate::practice::session_store::{
    ExerciseAssessment, ExerciseOutcome, PracticeSession, PracticeStep,
};
use crate::practice::session_ui::preparation::{DirectExercise, PreparedExercise};

pub struct ExerciseRenderContext<'a> {
    pub saved: &'a PracticeSession,
    pub step: &'a PracticeStep,
    pub on_outcome: &'a Callback<ExerciseOutcome>,
    pub on_retry: &'a Callback<MouseEvent>,
    pub on_hanzi_ready_change: &'a Callback<bool>,
}

impl ExerciseRenderContext<'_> {
    pub fn vocabulary_query(&self) -> HashMap<String, String> {
        let mut query = self
            .saved
            .vocabulary
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<HashMap<_, _>>();
        query.insert("rounds".to_owned(), "1".to_owned());
        query
    }

    pub fn completed_callback(&self) -> Callback<()> {
        let on_outcome = self.on_outcome.clone();
        Callback::from(move |()| on_outcome.emit(ExerciseOutcome::Completed))
    }

    pub fn assessment_callback(&self) -> Callback<ExerciseAssessment> {
        let on_outcome = self.on_outcome.clone();
        Callback::from(move |assessment| on_outcome.emit(ExerciseOutcome::Assessed(assessment)))
    }

    pub fn binary_score_callback(&self) -> Callback<bool> {
        let on_assessment = self.assessment_callback();
        Callback::from(move |correct| on_assessment.emit(ExerciseAssessment::binary(correct)))
    }
}

mod authored;
mod build_hanzi;
mod character_hunt;
mod generated;
mod listening_choice;
mod quiz;
mod sentence_builder;
mod sentence_transformation;
mod speaking;
mod spot_mistake;
#[cfg(debug_assertions)]
mod test_exercise;
mod vocabulary;
mod write_hanzi;

pub fn render_registered(context: &ExerciseRenderContext<'_>, prepared: &PreparedExercise) -> Html {
    match prepared {
        PreparedExercise::Quiz(round) => quiz::render(context, round.clone()),
        PreparedExercise::Vocabulary(exercise) => vocabulary::render(context, exercise.clone()),
        PreparedExercise::Listening(exercise) => {
            listening_choice::render(context, exercise.clone())
        }
        PreparedExercise::Direct(exercise) => match exercise {
            DirectExercise::Authored => authored::render(context),
            DirectExercise::BuildHanzi => build_hanzi::render(context),
            DirectExercise::CharacterHunt => character_hunt::render(context),
            DirectExercise::Generated => generated::render(context),
            DirectExercise::SentenceBuilder => sentence_builder::render(context),
            DirectExercise::SentenceTransformation => sentence_transformation::render(context),
            DirectExercise::Speaking => speaking::render(context),
            DirectExercise::SpotMistake => spot_mistake::render(context),
            #[cfg(debug_assertions)]
            DirectExercise::Test => test_exercise::render(context),
            DirectExercise::WriteHanzi => write_hanzi::render(context),
        },
        PreparedExercise::Inactive => html! {
            <p role="alert">{"Exercise preparation is missing. Return to Practice to restart the session."}</p>
        },
    }
}
