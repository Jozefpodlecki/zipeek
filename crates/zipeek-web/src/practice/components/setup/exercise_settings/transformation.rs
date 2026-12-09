use super::grammar_picker::GrammarPatternPicker;
use super::widgets::{ConfigChoice, ConfigOptionCards, ConfigPanel, ConfigSwitch, PanelMarker};
use zipeek_application::practice::SentenceTransformationOptions;
use crate::practice::state::setup_flow::PracticeSetupAction;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::sentence_transformation::AnswerMode;

#[derive(Properties, PartialEq)]
pub struct TransformationSettingsProps {
    pub options: SentenceTransformationOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(TransformationSettings)]
pub fn transformation_settings(props: &TransformationSettingsProps) -> Html {
    let on_patterns = props
        .on_action
        .reform(PracticeSetupAction::SetTransformationPatterns);
    let on_pinyin = props
        .on_action
        .reform(PracticeSetupAction::SetTransformationShowPinyin);
    let choices = [
        (
            AnswerMode::Tiles,
            "tiles",
            "Word tiles",
            IconData::LUCIDE_LAYERS,
            "Arrange words and phrases",
        ),
        (
            AnswerMode::Typing,
            "typing",
            "Typing",
            IconData::LUCIDE_KEYBOARD,
            "Write the full sentence",
        ),
        (
            AnswerMode::Both,
            "both",
            "Mixed",
            IconData::LUCIDE_SHUFFLE,
            "Alternate methods per question",
        ),
    ]
    .into_iter()
    .map(|(mode, id, label, icon, description)| ConfigChoice {
        id,
        label,
        icon: Some(icon),
        description,
        selected: props.options.answer_mode == mode,
        on_select: props
            .on_action
            .reform(move |()| PracticeSetupAction::SetTransformationAnswerMode(mode)),
    })
    .collect::<Vec<_>>();
    html! {
        <ConfigPanel marker={PanelMarker::Transformation}>
            <GrammarPatternPicker selected={props.options.patterns} on_change={on_patterns} />
            <ConfigOptionCards label="Answer method" {choices} />
            <ConfigSwitch label="Show pinyin" checked={props.options.show_pinyin} on_change={on_pinyin} />
        </ConfigPanel>
    }
}
