use yew::prelude::*;
use zipeek_application::practice::{AuthoredEdit, ExerciseOptionEdit};
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_ui::typography::Typography;

use super::super::widgets::{
    ConfigButton, ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigSection, ConfigSwitch,
};

#[derive(Properties, PartialEq)]
pub struct AuthoredSettingsProps {
    pub exercise: &'static str,
    pub options: AuthoredOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(AuthoredSettings)]
pub fn authored_settings(props: &AuthoredSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_cloze = action.reform(move |cloze_meaning| {
        ExerciseOptionEdit::SetAuthored(AuthoredEdit::ClozeMeaning(cloze_meaning))
    });
    let on_mistake = action.reform(move |mistake_meaning| {
        ExerciseOptionEdit::SetAuthored(AuthoredEdit::MistakeMeaning(mistake_meaning))
    });
    let on_strict = action.reform(move |dictation_strict| {
        ExerciseOptionEdit::SetAuthored(AuthoredEdit::DictationStrict(dictation_strict))
    });
    let on_pinyin = action.reform(move |speaking_pinyin| {
        ExerciseOptionEdit::SetAuthored(AuthoredEdit::SpeakingPinyin(speaking_pinyin))
    });
    let on_meaning = action.reform(move |speaking_meaning| {
        ExerciseOptionEdit::SetAuthored(AuthoredEdit::SpeakingMeaning(speaking_meaning))
    });
    html! { <ConfigPanel>
        {match props.exercise {
            "fill-blank" => html! { <>
                <ConfigSection label="Missing content"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Mixed"),(1,"Vocabulary"),(2,"Grammar particles")].into_iter().map(|(cloze_grammar,label)| {
                        let on_select = action.reform(move |()| ExerciseOptionEdit::SetAuthored(AuthoredEdit::ClozeGrammar(cloze_grammar)));
                        html! { <ConfigButton id={cloze_grammar.to_string()} {label} compact={true} selected={options.cloze_grammar==cloze_grammar} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection>
                <ConfigSection label="Answer method"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Typing"),(1,"Word tiles"),(2,"Mixed")].into_iter().map(|(cloze_mode,label)| {
                        let on_select = action.reform(move |()| ExerciseOptionEdit::SetAuthored(AuthoredEdit::ClozeMode(cloze_mode)));
                        html! { <ConfigButton id={cloze_mode.to_string()} {label} compact={true} selected={options.cloze_mode==cloze_mode} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection>
                <ConfigSwitch label="Show context translation" checked={options.cloze_meaning} on_change={on_cloze}/>
            </> },
            "spot-mistake" => html! { <><ConfigSection label="Answer method"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Identify and correct"),(1,"Identify only"),(2,"Mixed")].into_iter().map(|(mistake_mode,label)| {
                        let on_select = action.reform(move |()| ExerciseOptionEdit::SetAuthored(AuthoredEdit::MistakeMode(mistake_mode)));
                        html! { <ConfigButton id={mistake_mode.to_string()} {label} compact={true} selected={options.mistake_mode==mistake_mode} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection><ConfigSwitch label="Show intended meaning" checked={options.mistake_meaning} on_change={on_mistake}/></> },
            "audio-dictation" => html! { <>
                <ConfigSection label="Audio plays"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Unlimited"),(1,"1"),(2,"2"),(3,"3")].into_iter().map(|(dictation_replays,label)| {
                        let on_select = action.reform(move |()| ExerciseOptionEdit::SetAuthored(AuthoredEdit::DictationReplays(dictation_replays)));
                        html! { <ConfigButton id={dictation_replays.to_string()} {label} compact={true} selected={options.dictation_replays==dictation_replays} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection>
                <ConfigSwitch label="Require exact punctuation" checked={options.dictation_strict} on_change={on_strict}/>
            </> },
            "speaking" => html! { <>
                <ConfigSwitch label="Show pinyin" checked={options.speaking_pinyin} on_change={on_pinyin}/>
                <ConfigSwitch label="Show translation" checked={options.speaking_meaning} on_change={on_meaning}/>
                <p class={Typography::Caption.class()}>{"Local recording with optional spoken-text verification. No pronunciation score."}</p>
            </> },
            _ => Html::default(),
        }}
    </ConfigPanel> }
}
