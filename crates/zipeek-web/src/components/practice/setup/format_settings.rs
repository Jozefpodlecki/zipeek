use super::exercise_settings::widgets::{ButtonMarker, ConfigButton, ConfigLayout, ConfigMultiSelect, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, MultiSelectChoice};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::practice_draft::{MatchingColumnOrder, PracticeDraft};

#[derive(Properties, PartialEq)]
pub struct PracticeFormatSettingsProps {
    pub draft: PracticeDraft,
    pub family: String,
    pub on_toggle: Callback<ExerciseVariant>,
    pub on_column_order: Callback<MatchingColumnOrder>,
    pub pair_count: u8,
    pub on_pair_count: Callback<u8>,
    #[prop_or_default]
    pub children: Children,
}

#[derive(Properties, PartialEq)]
struct MatchingColumnOrderProps {
    formats: Vec<ExerciseVariant>,
    order: MatchingColumnOrder,
    on_change: Callback<MatchingColumnOrder>,
}

#[function_component(MatchingColumnOrderSettings)]
fn matching_column_order_settings(props: &MatchingColumnOrderProps) -> Html {
    let (standard_label, reversed_label) = match props.formats.as_slice() {
        [ExerciseVariant::MatchingHanziMeaning] => ("Hanzi / Meaning", "Meaning / Hanzi"),
        [ExerciseVariant::MatchingAudioHanzi] => ("Audio / Hanzi", "Audio / Hanzi"),
        [ExerciseVariant::MatchingAudioMeaning] => ("Audio / Meaning", "Audio / Meaning"),
        [ExerciseVariant::MatchingEnglishPinyin] => ("Meaning / Pinyin", "Pinyin / Meaning"),
        [ExerciseVariant::MatchingPinyinHanzi] => ("Pinyin / Hanzi", "Hanzi / Pinyin"),
        _ => ("Prompts / Answers", "Answers / Prompts"),
    };

    html! {
        <fieldset data-matching-column-order="" class="space-y-2 border-t border-line pt-3">
            <legend class="font-semibold">{"Column order"}</legend>
            <ConfigOptionGroup layout={ConfigLayout::Segments}>
                {for [(MatchingColumnOrder::Standard, standard_label), (MatchingColumnOrder::Reversed, reversed_label)].into_iter().map(|(choice, label)| {
                    let on_select = props.on_change.reform(move |()| choice);
                    html! { <ConfigButton key={choice.query_value()} id={choice.query_value()} label={label}
                        selected={props.order == choice} marker={ButtonMarker::MatchingOrder} compact={true} {on_select} /> }
                })}
            </ConfigOptionGroup>
        </fieldset>
    }
}

#[function_component(PracticeFormatSettings)]
pub fn format_settings(props: &PracticeFormatSettingsProps) -> Html {
    let mcq = props.family == "multiple-choice";
    let selected_formats = props.draft.selected_formats();
    let format_settings_content = if mcq {
        Html::default()
    } else {
        html! {
            <>
                <div data-matching-pair-count="">
                    <ConfigNumberPicker label="Pairs per round" min={2u8} max={7u8} selected={props.pair_count}
                        on_change={props.on_pair_count.clone()} marker={ButtonMarker::PairCount} />
                </div>
                {if props.draft.matching_formats.iter().any(|format| !matches!(format, ExerciseVariant::MatchingAudioHanzi | ExerciseVariant::MatchingAudioMeaning)) {
                    html! { <MatchingColumnOrderSettings
                        formats={props.draft.matching_formats.clone()}
                        order={props.draft.matching_column_order}
                        on_change={props.on_column_order.clone()}
                    /> }
                } else { Html::default() }}
            </>
        }
    };
    let missing_format_warning = if props
        .draft
        .active_formats()
        .iter()
        .any(|variant| variant.is_mcq() == mcq)
    {
        Html::default()
    } else {
        html! {
            <p role="status" class="text-sm text-amber-400">
                {"Choose at least one format before starting this exercise."}
            </p>
        }
    };

    html! {
        <ConfigPanel family={Some(AttrValue::from(props.family.clone()))}>
            {for props.children.iter()}
            <ConfigMultiSelect label="Question formats" marker={ButtonMarker::Format} icon={Some(IconData::LUCIDE_ARROW_LEFT_RIGHT)}
                choices={ExerciseVariant::ALL.into_iter().filter(|variant| variant.is_mcq() == mcq).map(|variant| MultiSelectChoice {
                    id: variant.seed_token(), label: variant.label(), selected: selected_formats.contains(&variant),
                    on_toggle: props.on_toggle.reform(move |()| variant),
                }).collect::<Vec<_>>()} />
            {format_settings_content}
            {missing_format_warning}
        </ConfigPanel>
    }
}
