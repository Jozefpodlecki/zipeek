use yew::prelude::*;
use zipeek_application::practice::ExerciseOptionEdit;

use crate::practice::state::setup_flow::PracticeSetupAction;
use zipeek_exercises::practice_draft::PracticeDraft;

use super::super::format_settings::PracticeFormatSettings;
use super::widgets::ConfigSwitch;

#[derive(Properties, PartialEq)]
pub struct MatchingSettingsProps {
    pub draft: PracticeDraft,
    pub family: &'static str,
    pub pair_count: u8,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(MatchingSettings)]
pub fn matching_settings(props: &MatchingSettingsProps) -> Html {
    let on_toggle = {
        let on_action = props.on_action.clone();
        Callback::from(move |variant| {
            on_action.emit(PracticeSetupAction::ToggleFormat(variant));
        })
    };
    let on_order = {
        let on_action = props.on_action.clone();
        Callback::from(move |order| {
            on_action.emit(PracticeSetupAction::SetMatchingColumnOrder(order));
        })
    };
    let on_pairs = {
        let on_action = props.on_action.clone();
        Callback::from(move |count| {
            on_action.emit(PracticeSetupAction::EditOptions(
                ExerciseOptionEdit::SetMatchingPairs(count),
            ));
        })
    };
    let on_pinyin = {
        let on_action = props.on_action.clone();
        Callback::from(move |enabled: bool| {
            on_action.emit(PracticeSetupAction::EditOptions(
                ExerciseOptionEdit::SetMatchingShowPinyin(enabled),
            ))
        })
    };
    let on_audio = props.on_action.reform(|value| {
        PracticeSetupAction::EditOptions(ExerciseOptionEdit::SetMatchingPlayHanziAudio(value))
    });
    html! {
        <PracticeFormatSettings
            draft={props.draft.clone()}
            family={props.family.to_owned()}
            on_toggle={on_toggle}
            on_column_order={on_order}
            pair_count={props.pair_count}
            on_pair_count={on_pairs}
        >
            if props.family == "matching" {
                <div class="space-y-2">
                    <div data-matching-pinyin="">
                        <ConfigSwitch
                            label="Pinyin under Hanzi"
                            checked={props.show_pinyin}
                            on_change={on_pinyin}
                        />
                    </div>
                    <div data-matching-hanzi-audio="">
                        <ConfigSwitch
                            label="Play audio on Hanzi click"
                            checked={props.play_hanzi_audio}
                            on_change={on_audio}
                        />
                    </div>
                </div>
            }
        </PracticeFormatSettings>
    }
}
