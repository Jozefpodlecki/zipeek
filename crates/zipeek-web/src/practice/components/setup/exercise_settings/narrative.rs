use zipeek_application::practice::ExerciseOptionEdit;
use super::grammar_picker::GrammarPatternPicker;
use super::widgets::{ConfigNumberPicker, ConfigPanel, ConfigRadio, ConfigSwitch, PanelMarker};
use zipeek_application::practice::GrammarSelection;

use yew::prelude::*;
use zipeek_exercises::ai_narrative::{NarrativeSettings, StoryPinyinVisibility};

#[derive(Properties, PartialEq)]
pub struct NarrativeSettingsProps {
    pub exercise_id: &'static str,
    pub settings: NarrativeSettings,
    pub patterns: GrammarSelection,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(NarrativeSettingsPanel)]
pub fn narrative_settings(props: &NarrativeSettingsProps) -> Html {
    let dialogue = props.exercise_id == "conversation-practice";
    let chat = props.exercise_id == "dialogue-response";
    let value = if dialogue {
        props.settings.dialogue_turns
    } else {
        props.settings.passage_sentences
    };
    let on_count = props.on_action.reform(move |count: u8| {
        if dialogue {
            ExerciseOptionEdit::SetDialogueTurns(count)
        } else {
            ExerciseOptionEdit::SetPassageSentences(count)
        }
    });
    html! {
        <ConfigPanel marker={PanelMarker::Narrative}>
            if chat {
                <ConfigNumberPicker
                    label="Reply choices"
                    min={2u8}
                    max={3u8}
                    selected={props.settings.chat_choices}
                    on_change={props.on_action.reform(ExerciseOptionEdit::SetChatChoices)}
                />
            } else {
            <ConfigNumberPicker label={if dialogue { "Dialogue rounds" } else { "Passage sentences" }}
                description={if dialogue { "Choose 5 to 10 conversational turns." } else { "Generate a multiline passage of 5 to 10 complete sentences." }}
                min={5u8} max={10u8} selected={value} on_change={on_count} />
            }
            if props.exercise_id == "story-builder" {
                <ConfigNumberPicker
                    label="Missing words"
                    min={2u8}
                    max={6u8.min(props.settings.passage_sentences)}
                    selected={props.settings.story_gaps}
                    on_change={props.on_action.reform(ExerciseOptionEdit::SetStoryGaps)}
                />
                <fieldset class="min-w-0 space-y-2"><legend class="text-sm font-medium">{"Show pinyin"}</legend>
                    <div class="flex flex-wrap gap-1 rounded-lg border border-line bg-raised p-1">
                        {for StoryPinyinVisibility::ALL.into_iter().enumerate().map(|(index, (visibility, label))| {
                            let on_select = props.on_action.reform(move |()| ExerciseOptionEdit::SetStoryPinyin(visibility));
                            html! { <ConfigRadio name="story-pinyin" id={index.to_string()} {label} checked={props.settings.story_pinyin == visibility} {on_select} compact=true /> }
                        })}
                    </div>
                </fieldset>
            }
            if props.exercise_id == "reading-comprehension" {
                <ConfigSwitch label="Show pinyin beneath passage sentences" checked={props.settings.reading_pinyin} on_change={props.on_action.reform(ExerciseOptionEdit::SetReadingPinyin)} />
            }
            if dialogue || chat {
                <ConfigSwitch label="Show speaker pinyin" checked={props.settings.conversation_pinyin} on_change={props.on_action.reform(ExerciseOptionEdit::SetConversationPinyin)} />
            }
            <GrammarPatternPicker selected={props.patterns} on_change={props.on_action.reform(ExerciseOptionEdit::SetNarrativeGrammar)}/>
        </ConfigPanel>
    }
}
