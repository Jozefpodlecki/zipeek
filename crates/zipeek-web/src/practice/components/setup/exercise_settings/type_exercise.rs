use super::widgets::{
    ConfigLayout, ConfigPanel, ConfigSwitch, PanelMarker, config_radio_group,
    RadioMarker, SwitchMarker,
};
use yew::prelude::*;
use zipeek_application::practice::{ExerciseConfiguration, ExerciseOptionEdit};
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

use zipeek_exercises::answer_policy::AnswerPolicy;
use zipeek_exercises::typed_vocabulary::TypeExerciseOptions;
use zipeek_exercises::typed_vocabulary::TypePromptKind;
use zipeek_exercises::typed_vocabulary::TypedAnswerKind;

#[derive(Properties, PartialEq)]
pub struct TypeSettingsProps {
    pub options: TypeExerciseOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(TypeSettings)]
pub fn type_settings(props: &TypeSettingsProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let definition = match database.exercise_catalogue().require("type") {
        Ok(definition) => definition,
        Err(error) => return html! { <p role="alert">{error.to_string()}</p> },
    };
    let on_retry = {
        let on_action = props.on_action.clone();
        Callback::from(move |value: bool| {
            on_action.emit(ExerciseOptionEdit::SetTypeExerciseRetry(value))
        })
    };
    let on_hint = {
        let on_action = props.on_action.clone();
        Callback::from(move |value: bool| {
            on_action.emit(ExerciseOptionEdit::SetTypeExerciseHint(value))
        })
    };
    let answer_kinds = definition.configuration.options_for("answer_kind").into_iter().filter_map(|option| {
        let kind = match option.text_value.as_deref()? {
            "pinyin" => TypedAnswerKind::Pinyin,
            "hanzi" => TypedAnswerKind::Hanzi,
            "english_gloss" => TypedAnswerKind::EnglishGloss,
            "chinese_meaning" => TypedAnswerKind::ChineseMeaning,
            _ => return None,
        };
        let candidate = props.options.with_answer_kind(kind);
        if ExerciseConfiguration::TypeExercise(candidate).validate_catalogue(definition).is_err() { return None; }
        Some((kind.id(), kind, option.title.clone(), option.description.clone().unwrap_or_default()))
    });
    let prompt_kinds = definition.configuration.options_for("prompt_kind").into_iter().filter_map(|option| {
        let kind = match option.text_value.as_deref()? {
            "hanzi" => TypePromptKind::Hanzi,
            "pinyin" => TypePromptKind::Pinyin,
            "english_meaning" => TypePromptKind::EnglishMeaning,
            _ => return None,
        };
        let candidate = TypeExerciseOptions { prompt_kind: kind, ..props.options };
        if ExerciseConfiguration::TypeExercise(candidate).validate_catalogue(definition).is_err() { return None; }
        Some((kind.id(), kind, option.title.clone(), option.description.clone().unwrap_or_default()))
    });
    html! {
        <ConfigPanel marker={PanelMarker::Typing}>
            <fieldset class="space-y-2" data-type-answer-options="">
                <legend class="font-semibold">{"Required answer"}</legend>
                {config_radio_group("type-answer-kind", "Required answer", ConfigLayout::Segments, RadioMarker::TypedChoice,
                    answer_kinds, props.options.answer_kind,
                    props.on_action.reform(ExerciseOptionEdit::SetTypeAnswerKind))}
            </fieldset>
            <fieldset class="space-y-2" data-type-prompt-options="">
                <legend class="font-semibold">{"Question cue"}</legend>
                {config_radio_group("type-prompt-kind", "Question cue", ConfigLayout::Segments, RadioMarker::TypedChoice,
                    prompt_kinds, props.options.prompt_kind,
                    props.on_action.reform(ExerciseOptionEdit::SetTypePromptKind))}
            </fieldset>
            <fieldset class="space-y-3" data-practice-answer-options="">
                <legend class="font-semibold">{"Answer options"}</legend>
                <ConfigSwitch
                    checked={props.options.answer_policy == AnswerPolicy::RetryUntilCorrect}
                    on_change={on_retry}
                    label="Allow retry after an incorrect answer"
                    marker={SwitchMarker::Retry}
                />
                <ConfigSwitch
                    checked={props.options.show_hint}
                    on_change={on_hint}
                    label="Show the expected answer as an input hint"
                    description="Guided copying, not independent recall."
                    marker={SwitchMarker::Hint}
                />
            </fieldset>
        </ConfigPanel>
    }
}
