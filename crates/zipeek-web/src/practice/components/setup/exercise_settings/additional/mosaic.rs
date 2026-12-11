use yew::prelude::*;
use zipeek_application::practice::{ExerciseOptionEdit, MosaicEdit};
use zipeek_exercises::word_mosaics::MosaicOptions;

use super::super::widgets::{
    ConfigButton, ConfigLayout, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, ConfigSection,
    ConfigSwitch,
};

#[derive(Properties, PartialEq)]
pub struct MosaicSettingsProps {
    pub options: MosaicOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(MosaicSettings)]
pub fn mosaic_settings(props: &MosaicSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_pairs = action
        .reform(move |pairs| ExerciseOptionEdit::SetMosaic(MosaicEdit::Pairs(pairs)));
    let on_pinyin = action
        .reform(move |pinyin| ExerciseOptionEdit::SetMosaic(MosaicEdit::Pinyin(pinyin)));
    html! { <ConfigPanel>
        <ConfigSection label="Word length"><ConfigOptionGroup layout={ConfigLayout::Segments}>
            {for [(0u8,"Mixed"),(1,"1 Hanzi"),(2,"2 Hanzi"),(3,"3 Hanzi"),(4,"4+ Hanzi")].into_iter().map(|(length,label)| {
                let on_select = action.reform(move |()| ExerciseOptionEdit::SetMosaic(MosaicEdit::Length(length)));
                html! { <ConfigButton id={length.to_string()} {label} compact={true} selected={options.length==length} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigNumberPicker
            label="Pairs per round"
            min={2u8}
            max={8u8}
            selected={options.pairs}
            on_change={on_pairs}
        />
        <ConfigSwitch label="Show pinyin" checked={options.pinyin} on_change={on_pinyin}/>
    </ConfigPanel> }
}
