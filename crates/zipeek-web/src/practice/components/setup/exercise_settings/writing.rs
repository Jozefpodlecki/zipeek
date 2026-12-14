use super::widgets::{
    ConfigLayout, ConfigPanel, ConfigSection, ConfigSwitch, config_radio_group,
    PanelMarker, RadioMarker, SwitchMarker,
};
use yew::prelude::*;
use zipeek_application::practice::ExerciseOptionEdit;
use zipeek_application::practice::{StrokeAssistance, WriteHanziOptions, WritingGuidance};
use zipeek_pedagogy::writing::{PrefillAmount, WritingCharacterPolicy, WritingMode};

#[derive(Properties, PartialEq)]
pub struct WritingSettingsProps {
    pub options: WriteHanziOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(WritingSettings)]
pub fn writing_settings(props: &WritingSettingsProps) -> Html {
    let on_mode = props.on_action.reform(ExerciseOptionEdit::SetWritingMode);
    let on_prefill = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingPrefill);
    let on_policy = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingCharacterPolicy);
    let on_guidance = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingGuidance);
    let on_assistance = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingAssistance);
    let on_animation = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingAnimation);
    let on_pinyin = props.on_action.reform(ExerciseOptionEdit::SetWritingPinyin);
    let on_meaning = props
        .on_action
        .reform(ExerciseOptionEdit::SetWritingMeaning);
    let on_audio = props.on_action.reform(ExerciseOptionEdit::SetWritingAudio);
    let selected_key = match props.options.guidance {
        WritingGuidance::None => "none",
        WritingGuidance::StartCue => "start",
        WritingGuidance::FullGuide => "full",
    };
    html! {
        <ConfigPanel marker={PanelMarker::Writing}>
            <ConfigSection label="Characters">
                {config_radio_group("write-hanzi-character-policy", "Characters", ConfigLayout::Cards,
                    RadioMarker::WritingCharacterPolicy,
                    [("skip-trivial", WritingCharacterPolicy::SkipTrivial, "Skip trivial", "Skip basic forms such as 一, 二 and 十"),
                     ("include-all", WritingCharacterPolicy::IncludeAll, "All characters", "Practise every Hanzi in the word")],
                    props.options.character_policy, on_policy)}
            </ConfigSection>
            <ConfigSection label="Writing mode">
                {config_radio_group("write-hanzi-mode", "Writing mode", ConfigLayout::Cards, RadioMarker::WritingMode,
                    [("full", WritingMode::Full, "Complete character", ""), ("remaining", WritingMode::Remaining, "Remaining strokes", ""),
                     ("mixed", WritingMode::Mixed, "Mixed", "")], props.options.mode, on_mode)}
            </ConfigSection>
            if props.options.mode != WritingMode::Full {
                <ConfigSection label="Pre-drawn strokes">
                    {config_radio_group("write-hanzi-prefill", "Pre-drawn strokes", ConfigLayout::Segments, RadioMarker::WritingPrefill,
                        [("quarter", PrefillAmount::Quarter, "25%", ""), ("half", PrefillAmount::Half, "50%", ""),
                         ("three-quarters", PrefillAmount::ThreeQuarters, "75%", ""), ("random", PrefillAmount::Random, "Random", "")],
                        props.options.prefill, on_prefill)}
                </ConfigSection>
            }
            <div data-writing-guidance={selected_key}>
                <ConfigSection label="Guidance">
                    {config_radio_group("write-hanzi-guidance", "Guidance", ConfigLayout::Cards, RadioMarker::WritingGuidance,
                        [("none", WritingGuidance::None, "None", "Write without stroke hints"),
                         ("start", WritingGuidance::StartCue, "Stroke hint", "Preview the next stroke direction, with more help after mistakes"),
                         ("full", WritingGuidance::FullGuide, "Full guide", "Show the next stroke outline and starting point")],
                        props.options.guidance, on_guidance)}
                </ConfigSection>
            </div>
            <ConfigSwitch label="Enable stroke-order animation" description="Show the Watch control while practising"
                checked={props.options.animation} marker={SwitchMarker::WritingAnimation} on_change={on_animation} />
            <div data-writing-assistance="">
                <ConfigSection label="Help after mistakes" description="After repeated unsuccessful attempts, demonstrate and complete only the current stroke. Assisted strokes are counted separately.">
                    {config_radio_group("write-hanzi-assistance", "Help after mistakes", ConfigLayout::Segments, RadioMarker::WritingAssistance,
                        [("three", StrokeAssistance::AfterThree, "After 3 mistakes", ""), ("five", StrokeAssistance::AfterFive, "After 5 mistakes", ""),
                         ("off", StrokeAssistance::Off, "Never advance automatically", "")], props.options.assistance, on_assistance)}
                </ConfigSection>
            </div>
            <div data-writing-prompt-settings="">
                <ConfigSection label="Word prompt" description="Choose which learning aids appear beneath the Hanzi title.">
                    <ConfigSwitch label="Show pinyin" description="Display the dictionary reading" checked={props.options.show_pinyin} marker={SwitchMarker::WritingPinyin} on_change={on_pinyin} />
                    <ConfigSwitch label="Show meaning" description="Display the dictionary definition" checked={props.options.show_meaning} marker={SwitchMarker::WritingMeaning} on_change={on_meaning} />
                    <ConfigSwitch label="Play pronunciation" description="Show a Mandarin Listen button" checked={props.options.playable_audio} marker={SwitchMarker::WritingAudio} on_change={on_audio} />
                </ConfigSection>
            </div>
        </ConfigPanel>
    }
}
