use super::exercise_settings::widgets::{
    ButtonMarker, ConfigButton, ConfigLayout, ConfigMultiSelect, ConfigSection,
    ConfigOptionGroup, ConfigPanel, MultiSelectChoice,
};
use yew::prelude::*;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::practice_draft::{MatchingColumnOrder, PracticeDraft};
use zipeek_ui::typography::Typography;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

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
    let database = use_dictionary().database().expect("Ready dictionary required");
    let definition = match database.exercise_catalogue().require(&props.family) {
        Ok(definition) => definition,
        Err(error) => return html! { <p role="alert">{error.to_string()}</p> },
    };
    let configuration = &definition.configuration;
    let mcq = props.family == "multiple-choice";
    let selected_formats = props.draft.selected_formats();
    let show_column_order = if mcq {
        false
    } else {
        let mut overrides = zipeek_db::practice::ExerciseParameterOverrides::new();
        overrides.insert("formats".to_owned(), props.draft.matching_formats.iter()
            .map(|format| format.seed_token().to_owned()).collect());
        configuration.resolve(None, &overrides).is_ok_and(|resolved| {
            configuration.is_visible("reverse_matching", &resolved)
        })
    };
    let format_settings_content = if mcq {
        Html::default()
    } else {
        html! {
            <>
                <div data-matching-pair-count="">
                    <ConfigSection label="Pairs per round">
                        <ConfigOptionGroup layout={ConfigLayout::Segments}>
                            {for configuration.options_for("pair_count").into_iter().filter_map(|option| {
                                let count = u8::try_from(option.integer_value?).ok()?;
                                Some(html! { <ConfigButton key={option.option_code.clone()} id={option.option_code.clone()}
                                    label={option.title.clone()} selected={props.pair_count == count} marker={ButtonMarker::PairCount}
                                    compact={true} on_select={props.on_pair_count.reform(move |()| count)} /> })
                            })}
                        </ConfigOptionGroup>
                    </ConfigSection>
                </div>
                {if show_column_order {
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
            <p role="status" class={Typography::Caption.class()}>
                {"Choose at least one format before starting this exercise."}
            </p>
        }
    };

    html! {
        <ConfigPanel family={Some(AttrValue::from(props.family.clone()))}>
            {for props.children.iter()}
            <ConfigMultiSelect label="Question formats" marker={ButtonMarker::Format}
                choices={configuration.options_for("formats").into_iter().filter_map(|option| {
                    let variant = ExerciseVariant::from_seed_token(option.variant_code.as_deref()?)?;
                    if variant.is_mcq() != mcq { return None; }
                    Some(MultiSelectChoice {
                        id: variant.seed_token().into(), label: option.title.clone().into(), selected: selected_formats.contains(&variant),
                        on_toggle: props.on_toggle.reform(move |()| variant),
                    })
                }).collect::<Vec<_>>()} />
            {format_settings_content}
            {missing_format_warning}
        </ConfigPanel>
    }
}
