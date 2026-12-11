use zipeek_application::practice::ExerciseOptionEdit;
use super::widgets::{
    ButtonMarker, ConfigButton, ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigSwitch,
    PanelMarker,
};
use yew::prelude::*;
use zipeek_exercises::practice_draft::TranslationDirection;

use crate::practice::state::setup_flow::PracticeSetupAction;

#[derive(Properties, PartialEq)]
pub struct TranslationSettingsProps {
    pub direction: TranslationDirection,
    pub show_pinyin: bool,
    pub show_slots: bool,
    pub highlight_boundary_words: bool,
    pub play_source_audio: bool,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(TranslationSettings)]
pub fn translation_settings(props: &TranslationSettingsProps) -> Html {
    let on_edit = props.on_action.reform(PracticeSetupAction::EditOptions);
    let on_pinyin = on_edit.reform(ExerciseOptionEdit::SetTranslationShowPinyin);
    let on_slots = on_edit.reform(ExerciseOptionEdit::SetTranslationShowSlots);
    let on_boundary = on_edit.reform(ExerciseOptionEdit::SetTranslationHighlightBoundaryWords);
    let on_audio = on_edit.reform(ExerciseOptionEdit::SetTranslationPlaySourceAudio);
    html! {
        <ConfigPanel marker={PanelMarker::Translation}>
            <fieldset data-translation-direction-setup="" class="space-y-2">
                <legend class="mb-2 text-sm font-semibold text-ink">{"Translation direction"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(TranslationDirection::Mixed, "mixed", "Mixed"), (TranslationDirection::ChineseToEnglish, "zh-to-en", "Chinese → English"), (TranslationDirection::EnglishToChinese, "en-to-zh", "English → Chinese")].into_iter().map(|(direction, id, label)| {
                        let on_select = props.on_action.reform(move |()| PracticeSetupAction::SetTranslationDirection(direction));
                        html! { <ConfigButton key={id} id={id} label={label} selected={props.direction == direction} marker={ButtonMarker::TranslationDirection} compact={true} {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </fieldset>
            <div class="space-y-2">
                <ConfigSwitch label="Show pinyin beneath Chinese source sentences" checked={props.show_pinyin} on_change={on_pinyin} />
                <ConfigSwitch label="Show answer slots" checked={props.show_slots} on_change={on_slots} />
                <ConfigSwitch label="Highlight first and last words" checked={props.highlight_boundary_words} on_change={on_boundary} />
                <ConfigSwitch label="Enable audio playback for Chinese source sentences" checked={props.play_source_audio} on_change={on_audio} />
            </div>
        </ConfigPanel>
    }
}
