use zipeek_application::practice::{ExerciseOptionEdit, PhraseEdit};
use yew::prelude::*;
use zipeek_exercises::phrase_builder::{PhraseGranularity, PhraseLayout, PhraseOptions};

use super::widgets::{ConfigButton, ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigSwitch};

#[derive(Properties, PartialEq)]
pub struct PhraseSettingsProps {
    pub options: PhraseOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(PhraseSettings)]
pub fn phrase_settings(props: &PhraseSettingsProps) -> Html {
    let options = props.options;
    let on_target = props.on_action.reform(move |show_target| {
        ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Target(show_target))
    });
    let on_pinyin = props.on_action.reform(move |show_pinyin| {
        ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Pinyin(show_pinyin))
    });
    let on_hint = props.on_action.reform(move |enable_hint| {
        ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Hint(enable_hint))
    });
    html! {
        <ConfigPanel>
            <fieldset class="space-y-2">
                <legend class="mb-2 text-sm font-semibold text-ink">{"Answer layout"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(PhraseLayout::FreeForm, "free-form", "Free area"), (PhraseLayout::Slots, "slots", "Slots"), (PhraseLayout::GroupedSlots, "grouped-slots", "Grouped slots")].into_iter().map(|(layout, id, label)| {
                        let on_select = props.on_action.reform(move |()| {
                            ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Layout(layout))
                        });
                        html! { <ConfigButton key={id} id={id} label={label} selected={options.layout == layout} compact=true {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </fieldset>
            <fieldset class="space-y-2">
                <legend class="mb-2 text-sm font-semibold text-ink">{"Tile granularity"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(PhraseGranularity::Hanzi, "hanzi", "Hanzi"), (PhraseGranularity::Words, "words", "Words"), (PhraseGranularity::Mixed, "mixed", "Mixed")].into_iter().map(|(granularity, id, label)| {
                        let on_select = props.on_action.reform(move |()| {
                            ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Granularity(granularity))
                        });
                        html! { <ConfigButton key={id} id={id} label={label} selected={options.granularity == granularity} compact=true {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </fieldset>
            <fieldset class="space-y-2">
                <legend class="mb-2 text-sm font-semibold text-ink">{"Distractors"}</legend>
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [0u8, 2, 4, 6, 8].into_iter().map(|distractors| {
                        let on_select = props.on_action.reform(move |()| {
                            ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Distractors(distractors))
                        });
                        html! { <ConfigButton key={distractors.to_string()} id={format!("distractors-{distractors}")} label={distractors.to_string()} selected={options.distractors == distractors} compact=true {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </fieldset>
            <ConfigSwitch label="Show target vocabulary" checked={options.show_target} on_change={on_target} />
            <ConfigSwitch label="Enable next-tile hint" checked={options.enable_hint} on_change={on_hint} />
            <ConfigSwitch label="Show dictionary Pinyin" checked={options.show_pinyin} on_change={on_pinyin} />
        </ConfigPanel>
    }
}
