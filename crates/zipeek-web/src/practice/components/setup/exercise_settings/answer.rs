use yew::prelude::*;

use zipeek_exercises::vocabulary_round::VocabularyExerciseOptions;
use crate::practice::state::setup_flow::PracticeSetupAction;

use super::super::answer_settings::PracticeAnswerSettings;

#[derive(Properties, PartialEq)]
pub struct AnswerSettingsProps {
    pub options: VocabularyExerciseOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(AnswerSettings)]
pub fn answer_settings(props: &AnswerSettingsProps) -> Html {
    let on_retry = {
        let on_action = props.on_action.clone();
        Callback::from(move |value| {
            on_action.emit(PracticeSetupAction::SetCharacterBuilderRetry(value))
        })
    };
    let on_audio = {
        let on_action = props.on_action.clone();
        Callback::from(move |value| {
            on_action.emit(PracticeSetupAction::SetCharacterBuilderAudio(value));
        })
    };
    let on_auto = {
        let on_action = props.on_action.clone();
        Callback::from(move |value| {
            on_action.emit(PracticeSetupAction::SetCharacterBuilderAutoCheck(value));
        })
    };

    html! {
        <PracticeAnswerSettings
            options={props.options}
            on_retry_incorrect={on_retry}
            on_show_audio={on_audio}
            on_auto_check={on_auto}
        />
    }
}
