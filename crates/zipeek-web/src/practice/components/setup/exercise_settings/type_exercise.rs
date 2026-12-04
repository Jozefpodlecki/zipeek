use super::widgets::{
    ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigRadio, ConfigSwitch, PanelMarker,
    RadioMarker, SwitchMarker,
};
use yew::prelude::*;

use crate::practice::options::AnswerPolicy;
use crate::practice::options::TypeExerciseOptions;
use crate::practice::options::TypePromptKind;
use crate::practice::options::TypedAnswerKind;
use crate::practice::state::setup_flow::PracticeSetupAction;

#[derive(Properties, PartialEq)]
pub struct TypeSettingsProps {
    pub options: TypeExerciseOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(TypeSettings)]
pub fn type_settings(props: &TypeSettingsProps) -> Html {
    let on_retry = {
        let on_action = props.on_action.clone();
        Callback::from(move |value: bool| {
            on_action.emit(PracticeSetupAction::SetTypeExerciseRetry(value))
        })
    };
    let on_hint = {
        let on_action = props.on_action.clone();
        Callback::from(move |value: bool| {
            on_action.emit(PracticeSetupAction::SetTypeExerciseHint(value))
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

            <p class="text-sm text-muted">{"Choose the displayed cue and the required written answer. Chinese meaning uses the selected dictionary word, not free-form semantic grading."}</p>
            <fieldset class="space-y-2" data-type-answer-options="">
                <legend class="font-semibold">{"Required answer"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>{for answer_kinds.into_iter().map(|kind| {
                    let on_action = props.on_action.clone();
                    let on_select = Callback::from(move |_| on_action.emit(PracticeSetupAction::SetTypeAnswerKind(kind)));
                    html! {
                        <ConfigRadio
                            key={kind.id()}
                            name="type-answer-kind"
                            id={kind.id()} marker={RadioMarker::TypedChoice} compact={true}
                            label={kind.label()}
                            checked={props.options.answer_kind == kind}
                            {on_select}
                        />
                    }
                })}</ConfigOptionGroup>
            </fieldset>
            <fieldset class="space-y-2" data-type-prompt-options="">
                <legend class="font-semibold">{"Question cue"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>{for prompt_kinds.into_iter().filter(|kind| (TypeExerciseOptions { prompt_kind: *kind, ..props.options }).valid()).map(|kind| {
                    let on_action = props.on_action.clone();
                    let on_select = Callback::from(move |_| on_action.emit(PracticeSetupAction::SetTypePromptKind(kind)));
                    html! {
                        <ConfigRadio
                            key={kind.id()}
                            name="type-prompt-kind"
                            id={kind.id()} marker={RadioMarker::TypedChoice} compact={true}
                            label={kind.label()}
                            checked={props.options.prompt_kind == kind}
                            {on_select}
                        />
                    }
                })}</ConfigOptionGroup>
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
