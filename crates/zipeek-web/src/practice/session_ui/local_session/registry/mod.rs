use std::collections::HashMap;
use yew::prelude::*;

use crate::practice::session_store::ExerciseAssessment;
use crate::practice::session_store::ExerciseOutcome;
use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeStep;

pub(super) struct ExerciseRenderContext<'a> {
    pub saved: &'a PracticeSession,
    pub step: &'a PracticeStep,
    pub query: &'a HashMap<String, String>,
    pub on_outcome: &'a Callback<ExerciseOutcome>,
    pub on_retry: &'a Callback<MouseEvent>,
    pub on_hanzi_ready_change: &'a Callback<bool>,
}

impl ExerciseRenderContext<'_> {
    pub fn completed_callback(&self) -> Callback<()> {
        let on_outcome = self.on_outcome.clone();
        Callback::from(move |()| on_outcome.emit(ExerciseOutcome::Completed))
    }

    /// Preferred boundary for evaluators that have a real verdict and full
    /// attempt evidence. The registry does not decide gameplay correctness.
    pub fn assessment_callback(&self) -> Callback<ExerciseAssessment> {
        let on_outcome = self.on_outcome.clone();
        Callback::from(move |assessment| on_outcome.emit(ExerciseOutcome::Assessed(assessment)))
    }

    /// Compatibility boundary for currently binary-only generated evaluators.
    /// Completion-only activities must continue to use `completed_callback`.
    pub fn binary_score_callback(&self) -> Callback<bool> {
        let on_assessment = self.assessment_callback();
        Callback::from(move |correct| on_assessment.emit(ExerciseAssessment::binary(correct)))
    }
}

pub(super) trait ExerciseDefinition: Sync {
    fn ids(&self) -> &'static [&'static str];
    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html;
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

use authored::AuthoredDefinition;
use build_hanzi::BuildHanziDefinition;
use character_hunt::CharacterHuntDefinition;
use generated::GeneratedDefinition;
use listening_choice::ListeningChoiceDefinition;
use quiz::QuizDefinition;
use sentence_builder::SentenceBuilderDefinition;
use sentence_transformation::SentenceTransformationDefinition;
use speaking::SpeakingDefinition;
use spot_mistake::SpotMistakeDefinition;
#[cfg(debug_assertions)]
use test_exercise::TestExerciseDefinition;
use vocabulary::VocabularyDefinition;
use write_hanzi::WriteHanziDefinition;

static DEFINITIONS: &[&dyn ExerciseDefinition] = &[
    #[cfg(debug_assertions)]
    &TestExerciseDefinition,
    &VocabularyDefinition,
    &GeneratedDefinition,
    &QuizDefinition,
    &CharacterHuntDefinition,
    &ListeningChoiceDefinition,
    &SpeakingDefinition,
    &WriteHanziDefinition,
    &BuildHanziDefinition,
    &SpotMistakeDefinition,
    &SentenceTransformationDefinition,
    &SentenceBuilderDefinition,
    &AuthoredDefinition,
];

pub(super) fn render_registered(context: &ExerciseRenderContext<'_>) -> Html {
    let id = context.step.exercise_id.as_str();
    match DEFINITIONS
        .iter()
        .find(|definition| definition.ids().contains(&id))
    {
        Some(definition) => definition.render(context),
        None => html! {
            <p role="status" class="text-sm text-muted">
                {"This exercise cannot run in the resumable session yet. You may skip it without earning a score, or return to setup to choose a supported exercise."}
            </p>
        },
    }
}

