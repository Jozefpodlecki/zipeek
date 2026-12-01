use super::widgets::{ConfigButton, ConfigLayout, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, ConfigSection, PanelMarker};
use std::iter::once;

use zipeek_exercises::sentence_transformation::pattern_for_seed;

use yew::prelude::*;
use zipeek_exercises::ai_narrative::NarrativeSettings;

use crate::reducers::practice_setup_flow::PracticeSetupAction;

#[derive(Properties, PartialEq)]
pub(super) struct NarrativeSettingsProps {
    pub exercise_id: &'static str,
    pub settings: NarrativeSettings,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(NarrativeSettingsPanel)]
pub(super) fn narrative_settings(props: &NarrativeSettingsProps) -> Html {
    let dialogue = props.exercise_id == "conversation-practice";
    let value = if dialogue {
        props.settings.dialogue_turns
    } else {
        props.settings.passage_sentences
    };
    let on_count = props.on_action.reform(move |count: u8| if dialogue { PracticeSetupAction::SetDialogueTurns(count) } else { PracticeSetupAction::SetPassageSentences(count) });
    html! {
        <ConfigPanel marker={PanelMarker::Narrative}>
            <ConfigNumberPicker label={if dialogue { "Dialogue rounds" } else { "Passage sentences" }}
                description={if dialogue { "Choose 5 to 10 conversational turns." } else { "Generate a multiline passage of 5 to 10 complete sentences." }}
                min={5u8} max={10u8} selected={value} on_change={on_count} />
            <ConfigSection label="Grammar focus">
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for once((0_u8, "Automatic".to_owned())).chain((1..=3).filter_map(|i| pattern_for_seed(0, i).map(|pattern| (i, pattern.to_owned())))).map(|(index, label)| {
                        let on_select = props.on_action.reform(move |()| PracticeSetupAction::SetNarrativeGrammar(index));
                        html! { <ConfigButton key={index} id={index.to_string()} label={label} selected={props.settings.grammar_pattern_index == index} compact={true} {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
        </ConfigPanel>
    }
}
