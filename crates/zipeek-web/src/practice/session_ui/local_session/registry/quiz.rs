use std::rc::Rc;

use yew::prelude::*;
use zipeek_exercises::local_quiz::QuizRound;

use crate::practice::session_ui::local_quiz_session::*;
use zipeek_application::practice::*;

use super::ExerciseRenderContext;

pub fn render(context: &ExerciseRenderContext<'_>, round: Rc<QuizRound>) -> Html {
    let saved = context.saved;
    let step = context.step;
    let mode = if round.format.is_mcq() {
        LocalQuizMode::MultipleChoice
    } else {
        LocalQuizMode::Matching
    };
    let (options, autoplay_audio) = match saved.exercise_configurations.get(&step.configuration_id) {
        Some(ExerciseConfiguration::Matching(options)) => (options.clone(), false),
        Some(ExerciseConfiguration::MultipleChoice(options)) => (MatchingConfiguration {
            show_pinyin: options.show_pinyin,
            play_hanzi_audio: options.play_hanzi_audio,
            ..MatchingConfiguration::default()
        }, options.autoplay_audio),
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
            recognition_eligible={step.generated_instance.is_none() && (!options.show_pinyin && !options.play_hanzi_audio && !autoplay_audio)}
            play_hanzi_audio={options.play_hanzi_audio}
            {autoplay_audio}
            matching_mistake_tolerance={saved.matching_mistake_tolerance}
            on_assessed={context.assessment_callback()}
            on_ready_change={Some(context.on_ready_change.clone())}
        />
    }
}
