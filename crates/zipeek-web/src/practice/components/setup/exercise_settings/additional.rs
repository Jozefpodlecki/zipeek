use super::widgets::{
    ConfigButton, ConfigLayout, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, ConfigSection,
    ConfigSwitch,
};
use crate::practice::state::setup_flow::PracticeSetupAction;
use yew::prelude::*;
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_exercises::build_hanzi::{AssemblyMode, BuildHanziOptions};
use zipeek_exercises::word_mosaics::MosaicOptions;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct BuildSettingsProps {
    pub options: BuildHanziOptions,
    pub on_action: Callback<PracticeSetupAction>,
}
#[function_component(BuildSettings)]
pub fn build_settings(props: &BuildSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_distractors = action.reform(move |distractors| {
        PracticeSetupAction::SetBuildHanzi(BuildHanziOptions {
            distractors,
            ..options
        })
    });
    let on_pinyin = action.reform(move |show_pinyin| {
        PracticeSetupAction::SetBuildHanzi(BuildHanziOptions {
            show_pinyin,
            ..options
        })
    });
    let on_meaning = action.reform(move |show_meaning| {
        PracticeSetupAction::SetBuildHanzi(BuildHanziOptions {
            show_meaning,
            ..options
        })
    });
    let on_audio = action.reform(move |audio| {
        PracticeSetupAction::SetBuildHanzi(BuildHanziOptions { audio, ..options })
    });
    html! { <ConfigPanel>
        <ConfigSection label="Assembly mode"><ConfigOptionGroup layout={ConfigLayout::Cards}>
            {for [(AssemblyMode::Guided,"guided","Guided","One missing component"),(AssemblyMode::Complete,"complete","Complete","Build every component"),(AssemblyMode::Mixed,"mixed","Mixed","Alternate both modes")].into_iter().map(|(mode,id,label,description)| {
                let on_select = action.reform(move |()| PracticeSetupAction::SetBuildHanzi(BuildHanziOptions { mode, ..options }));
                html! { <ConfigButton {id} {label} {description} selected={options.mode==mode} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigNumberPicker label="Distractor components" min={0u8} max={3u8} selected={options.distractors} on_change={on_distractors}/>
        <ConfigSection label="Component complexity"><ConfigOptionGroup layout={ConfigLayout::Segments}>
            {for [(0u8,"Mixed"),(2,"2 parts"),(3,"3 parts")].into_iter().map(|(complexity,label)| {
                let on_select = action.reform(move |()| PracticeSetupAction::SetBuildHanzi(BuildHanziOptions { complexity, ..options }));
                html! { <ConfigButton id={complexity.to_string()} {label} compact={true} selected={options.complexity==complexity} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigSwitch label="Show pinyin" checked={options.show_pinyin} on_change={on_pinyin}/>
        <ConfigSwitch label="Show word meaning" checked={options.show_meaning} on_change={on_meaning}/>
        <ConfigSwitch label="Audio hint" checked={options.audio} on_change={on_audio}/>
    </ConfigPanel> }
}

#[derive(Properties, PartialEq)]
pub struct MosaicSettingsProps {
    pub options: MosaicOptions,
    pub on_action: Callback<PracticeSetupAction>,
}
#[function_component(MosaicSettings)]
pub fn mosaic_settings(props: &MosaicSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_pairs = action
        .reform(move |pairs| PracticeSetupAction::SetMosaic(MosaicOptions { pairs, ..options }));
    let on_pinyin = action
        .reform(move |pinyin| PracticeSetupAction::SetMosaic(MosaicOptions { pinyin, ..options }));
    html! { <ConfigPanel>
        <ConfigSection label="Word length"><ConfigOptionGroup layout={ConfigLayout::Segments}>
            {for [(0u8,"Mixed"),(1,"1 Hanzi"),(2,"2 Hanzi"),(3,"3 Hanzi"),(4,"4+ Hanzi")].into_iter().map(|(length,label)| {
                let on_select = action.reform(move |()| PracticeSetupAction::SetMosaic(MosaicOptions { length, ..options }));
                html! { <ConfigButton id={length.to_string()} {label} compact={true} selected={options.length==length} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigNumberPicker label="Pairs per round" min={2u8} max={8u8} selected={options.pairs} on_change={on_pairs}/>
        <ConfigSwitch label="Show pinyin" checked={options.pinyin} on_change={on_pinyin}/>
    </ConfigPanel> }
}

#[derive(Properties, PartialEq)]
pub struct AuthoredSettingsProps {
    pub exercise: &'static str,
    pub options: AuthoredOptions,
    pub on_action: Callback<PracticeSetupAction>,
}
#[function_component(AuthoredSettings)]
pub fn authored_settings(props: &AuthoredSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_cloze = action.reform(move |cloze_meaning| {
        PracticeSetupAction::SetAuthored(AuthoredOptions {
            cloze_meaning,
            ..options
        })
    });
    let on_mistake = action.reform(move |mistake_meaning| {
        PracticeSetupAction::SetAuthored(AuthoredOptions {
            mistake_meaning,
            ..options
        })
    });
    let on_strict = action.reform(move |dictation_strict| {
        PracticeSetupAction::SetAuthored(AuthoredOptions {
            dictation_strict,
            ..options
        })
    });
    let on_pinyin = action.reform(move |speaking_pinyin| {
        PracticeSetupAction::SetAuthored(AuthoredOptions {
            speaking_pinyin,
            ..options
        })
    });
    let on_meaning = action.reform(move |speaking_meaning| {
        PracticeSetupAction::SetAuthored(AuthoredOptions {
            speaking_meaning,
            ..options
        })
    });
    html! { <ConfigPanel>
        {match props.exercise {
            "fill-blank" => html! { <>
                <ConfigSection label="Missing content"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Mixed"),(1,"Vocabulary"),(2,"Grammar particles")].into_iter().map(|(cloze_grammar,label)| {
                        let on_select = action.reform(move |()| PracticeSetupAction::SetAuthored(AuthoredOptions { cloze_grammar, ..options }));
                        html! { <ConfigButton id={cloze_grammar.to_string()} {label} compact={true} selected={options.cloze_grammar==cloze_grammar} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection>
                <ConfigSection label="Answer method"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Typing"),(1,"Word tiles"),(2,"Mixed")].into_iter().map(|(cloze_mode,label)| {
                        let on_select = action.reform(move |()| PracticeSetupAction::SetAuthored(AuthoredOptions { cloze_mode, ..options }));
                        html! { <ConfigButton id={cloze_mode.to_string()} {label} compact={true} selected={options.cloze_mode==cloze_mode} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection>
                <ConfigSwitch label="Show context translation" checked={options.cloze_meaning} on_change={on_cloze}/>
            </> },
            "spot-mistake" => html! { <><ConfigSection label="Answer method"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Identify and correct"),(1,"Identify only"),(2,"Mixed")].into_iter().map(|(mistake_mode,label)| {
                        let on_select = action.reform(move |()| PracticeSetupAction::SetAuthored(AuthoredOptions { mistake_mode, ..options }));
                        html! { <ConfigButton id={mistake_mode.to_string()} {label} compact={true} selected={options.mistake_mode==mistake_mode} {on_select}/> }
                    })}
                </ConfigOptionGroup></ConfigSection><ConfigSwitch label="Show intended meaning" checked={options.mistake_meaning} on_change={on_mistake}/></> },
            "audio-dictation" => html! { <>
                <ConfigSection label="Audio plays"><ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for [(0u8,"Unlimited"),(1,"1"),(2,"2"),(3,"3")].into_iter().map(|(dictation_replays,label)| {
                        let on_select = action.reform(move |()| PracticeSetupAction::SetAuthored(AuthoredOptions { dictation_replays, ..options }));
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
