use std::collections::HashMap;

use yew::prelude::*;
use crate::app::plugin_exercise_renderer;
use zipeek_services::dictionary::Database;

use crate::practice::session_ui::preparation::*;
use zipeek_application::practice::session::*;
use zipeek_pedagogy::learning::assessment::*;

pub struct ExerciseRenderContext<'a> {
    pub database: &'a Database,
    pub saved: &'a PracticeSession,
    pub step: &'a PracticeStep,
    pub contextual_image: Option<&'a str>,
    pub on_outcome: &'a Callback<ExerciseOutcome>,
    pub on_retry: &'a Callback<MouseEvent>,
    pub on_ready_change: &'a Callback<bool>,
}

impl ExerciseRenderContext<'_> {
    fn render_plugin(&self) -> Html {
        let Some(render) = plugin_exercise_renderer(self.database, &self.step.exercise_id) else {
            return html! {
                <p role="alert">
                    {"Exercise implementation is unavailable in this product."}
                </p>
            };
        };
        let Some(configuration) = self.saved.exercise_configurations.get(&self.step.configuration_id)
            .filter(|configuration| configuration.valid_for_exercise(&self.step.exercise_id)) else {
            return html! {
                <p role="alert">
                    {"Exercise configuration is missing or invalid."}
                </p>
            };
        };
        render(&zipeek_plugin_web::practice::ExerciseRenderRequest {
            configuration,
            step_id: &self.step.id,
            seed: self.step.instance_seed,
            session_seed: self.saved.scheduling_seed,
            configuration_ordinal: self.saved.steps.iter()
                .take_while(|step| step.id != self.step.id)
                .filter(|step| step.exercise_id == self.step.exercise_id
                    && step.configuration_id == self.step.configuration_id)
                .count(),
            vocabulary: self.vocabulary_query(),
            on_assessed: self.assessment_callback(),
            on_ready_change: self.on_ready_change.clone(),
        })
    }

    pub fn vocabulary_query(&self) -> HashMap<String, String> {
        let mut query = self.saved.vocabulary.query();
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

pub fn render_registered(context: &ExerciseRenderContext<'_>, prepared: &PreparedExercise) -> Html {
    match prepared {
        PreparedExercise::Quiz(round) => quiz::render(context, round.clone()),
        PreparedExercise::Vocabulary(exercise) => vocabulary::render(context, exercise.clone()),
        PreparedExercise::Listening(exercise) => {
            listening_choice::render(context, exercise.clone())
        }
        PreparedExercise::Speaking(exercise) => speaking::render(context, exercise.clone()),
        PreparedExercise::Direct(exercise) => match exercise {
            DirectExercise::Authored => authored::render(context),
            DirectExercise::Plugin => context.render_plugin(),
            DirectExercise::CharacterHunt => character_hunt::render(context),
            DirectExercise::Generated => generated::render(context),
            DirectExercise::SentenceBuilder => sentence_builder::render(context),
            DirectExercise::SentenceTransformation => sentence_transformation::render(context),
            DirectExercise::SpotMistake => spot_mistake::render(context),
            #[cfg(debug_assertions)]
            DirectExercise::Test => test_exercise::render(context),
        },
        PreparedExercise::Inactive => html! {
            <p role="alert">{"Exercise preparation is missing. Return to Practice to restart the session."}</p>
        },
    }
}
