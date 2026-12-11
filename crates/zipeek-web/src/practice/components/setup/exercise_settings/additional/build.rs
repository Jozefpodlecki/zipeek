use yew::prelude::*;
use zipeek_application::practice::{BuildHanziEdit, ExerciseOptionEdit};
use zipeek_exercises::build_hanzi::{AssemblyMode, BuildHanziOptions};

use super::super::widgets::{
    ConfigButton, ConfigLayout, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, ConfigSection,
    ConfigSwitch,
};

#[derive(Properties, PartialEq)]
pub struct BuildSettingsProps {
    pub options: BuildHanziOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(BuildSettings)]
pub fn build_settings(props: &BuildSettingsProps) -> Html {
    let options = props.options;
    let action = &props.on_action;
    let on_distractors = action.reform(move |distractors| {
        ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Distractors(distractors))
    });
    let on_pinyin = action.reform(move |show_pinyin| {
        ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Pinyin(show_pinyin))
    });
    let on_meaning = action.reform(move |show_meaning| {
        ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Meaning(show_meaning))
    });
    let on_audio = action.reform(move |audio| {
        ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Audio(audio))
    });
    html! { <ConfigPanel>
        <ConfigSection label="Assembly mode"><ConfigOptionGroup layout={ConfigLayout::Cards}>
            {for [(AssemblyMode::Guided,"guided","Guided","One missing component"),(AssemblyMode::Complete,"complete","Complete","Build every component"),(AssemblyMode::Mixed,"mixed","Mixed","Alternate both modes")].into_iter().map(|(mode,id,label,description)| {
                let on_select = action.reform(move |()| ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Mode(mode)));
                html! { <ConfigButton {id} {label} {description} selected={options.mode==mode} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigNumberPicker
            label="Distractor components"
            min={0u8}
            max={3u8}
            selected={options.distractors}
            on_change={on_distractors}
        />
        <ConfigSection label="Component complexity"><ConfigOptionGroup layout={ConfigLayout::Segments}>
            {for [(0u8,"Mixed"),(2,"2 parts"),(3,"3 parts")].into_iter().map(|(complexity,label)| {
                let on_select = action.reform(move |()| ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Complexity(complexity)));
                html! { <ConfigButton id={complexity.to_string()} {label} compact={true} selected={options.complexity==complexity} {on_select}/> }
            })}
        </ConfigOptionGroup></ConfigSection>
        <ConfigSwitch label="Show pinyin" checked={options.show_pinyin} on_change={on_pinyin}/>
        <ConfigSwitch label="Show word meaning" checked={options.show_meaning} on_change={on_meaning}/>
        <ConfigSwitch label="Audio hint" checked={options.audio} on_change={on_audio}/>
    </ConfigPanel> }
}
