use std::rc::Rc;

use yew::prelude::*;
use zipeek_exercises::local_quiz::QuizRound;

use crate::practice::session_store::{ExerciseConfiguration, MatchingConfiguration};
use crate::practice::session_ui::local_quiz_session::{LocalQuizMode, LocalQuizSession};

use super::ExerciseRenderContext;

pub fn render(context: &ExerciseRenderContext<'_>, round: Rc<QuizRound>) -> Html {
    let saved = context.saved;
    let step = context.step;
    let mode = if round.format.is_mcq() {
        LocalQuizMode::MultipleChoice
    } else {
        LocalQuizMode::Matching
    };
    let options = match saved.exercise_configurations.get(&step.configuration_id) {
        Some(ExerciseConfiguration::Matching(options)) => options.clone(),
        Some(ExerciseConfiguration::MultipleChoice(_)) => MatchingConfiguration::default(),
        _ => return html! { <p role="alert">{"Quiz configuration is missing or invalid."}</p> },
    };
    html! {
        <LocalQuizSession
            key={step.id.clone()}
            {mode}
            quiz_format={round.format.seed_token().to_owned()}
            {round}
            seed={step.instance_seed}
            reverse_matching={options.reverse_matching}
            show_pinyin={options.show_pinyin}
            recognition_eligible={step.generated_instance.is_none() && (mode == LocalQuizMode::MultipleChoice || (!options.show_pinyin && !options.play_hanzi_audio))}
            play_hanzi_audio={options.play_hanzi_audio}
            matching_mistake_tolerance={saved.matching_mistake_tolerance}
            on_assessed={context.assessment_callback()}
            on_ready_change={Some(context.on_hanzi_ready_change.clone())}
        />
    }
}
