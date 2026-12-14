use super::widgets::{
    ConfigLayout, ConfigPanel, ConfigSwitch, PanelMarker, config_radio_group,
    RadioMarker, SwitchMarker,
};
use yew::prelude::*;
use zipeek_application::practice::ExerciseOptionEdit;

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
    let answer_kinds = [
        TypedAnswerKind::Pinyin,
        TypedAnswerKind::Hanzi,
        TypedAnswerKind::EnglishGloss,
        TypedAnswerKind::ChineseMeaning,
    ];
    let prompt_kinds = [
        TypePromptKind::Hanzi,
        TypePromptKind::Pinyin,
        TypePromptKind::EnglishMeaning,
    ];
    html! {
        <ConfigPanel marker={PanelMarker::Typing}>
            <fieldset class="space-y-2" data-type-answer-options="">
                <legend class="font-semibold">{"Required answer"}</legend>
                {config_radio_group("type-answer-kind", "Required answer", ConfigLayout::Segments, RadioMarker::TypedChoice,
                    answer_kinds.into_iter().map(|kind| (kind.id(), kind, kind.label(), "")), props.options.answer_kind,
                    props.on_action.reform(ExerciseOptionEdit::SetTypeAnswerKind))}
            </fieldset>
            <fieldset class="space-y-2" data-type-prompt-options="">
                <legend class="font-semibold">{"Question cue"}</legend>
                {config_radio_group("type-prompt-kind", "Question cue", ConfigLayout::Segments, RadioMarker::TypedChoice,
                    prompt_kinds.into_iter().filter(|kind| (TypeExerciseOptions { prompt_kind: *kind, ..props.options }).valid())
                        .map(|kind| (kind.id(), kind, kind.label(), "")), props.options.prompt_kind,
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
