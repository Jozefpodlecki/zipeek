use super::exercise_settings::widgets::{ConfigPanel, ConfigSwitch, SwitchMarker};
use yew::prelude::*;

use crate::practice::options::VocabularyExerciseOptions;

#[derive(Properties, PartialEq)]
pub(crate) struct PracticeAnswerSettingsProps {
    pub options: VocabularyExerciseOptions,
    pub on_retry_incorrect: Callback<bool>,
    pub on_show_audio: Callback<bool>,
    pub on_auto_check: Callback<bool>,
}

#[function_component(PracticeAnswerSettings)]
pub(super) fn answer_settings(props: &PracticeAnswerSettingsProps) -> Html {
    html! {
        <ConfigPanel><fieldset class="space-y-2" data-practice-answer-options="">
            <legend class="px-2 font-semibold">{"Answer options"}</legend>
            <ConfigSwitch
                checked={props.options.retry_incorrect()}
                on_change={props.on_retry_incorrect.clone()}
                label="Allow retry after an incorrect answer"
                marker={SwitchMarker::Retry}
            />
            <ConfigSwitch
                checked={props.options.show_audio()}
                on_change={props.on_show_audio.clone()}
                label="Show pronunciation button"
                marker={SwitchMarker::Audio}
            />
            <ConfigSwitch
                checked={props.options.automatic_check()}
                on_change={props.on_auto_check.clone()}
                label="Check automatically when all slots are filled"
                description="Incorrect answers briefly highlight and return to the bank when retry is enabled."
                marker={SwitchMarker::AutoCheck}
            />
        </fieldset></ConfigPanel>
    }
}
