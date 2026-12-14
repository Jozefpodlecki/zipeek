use super::widgets::{
    ConfigLayout, ConfigPanel, ConfigSection, ConfigSwitch, config_radio_group,
    PanelMarker, RadioMarker,
};
use yew::prelude::*;
use zipeek_application::practice::ExerciseOptionEdit;
use zipeek_exercises::listening_choice::ListeningChoiceOptions;
use zipeek_exercises::listening_choice::ListeningHintVisibility;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ListeningSettingsProps {
    pub options: ListeningChoiceOptions,
    pub on_action: Callback<ExerciseOptionEdit>,
}

#[function_component(ListeningSettings)]
pub fn listening_settings(props: &ListeningSettingsProps) -> Html {
    let on_pinyin = props
        .on_action
        .reform(ExerciseOptionEdit::SetListeningPinyin);
    let on_meaning = props
        .on_action
        .reform(ExerciseOptionEdit::SetListeningMeaning);
    let on_autoplay = props
        .on_action
        .reform(ExerciseOptionEdit::SetListeningAutoplay);
    html! {
        <ConfigPanel marker={PanelMarker::Listening}>
            <p class={Typography::BodyMuted.class()}>{"Choose when to reveal learning aids. Hints apply to every answer choice."}</p>
            {for [("pinyin", "Show pinyin", props.options.pinyin, on_pinyin), ("meaning", "Show meanings", props.options.meaning, on_meaning)].into_iter().map(|(id, title, selected, on_change)| html! {
                <ConfigSection key={id} label={title}>
                    {config_radio_group(format!("listening-{id}"), title, ConfigLayout::Segments, RadioMarker::Listening,
                        [("never", ListeningHintVisibility::Never, "Never"), ("after", ListeningHintVisibility::AfterAnswer, "After answering"),
                         ("always", ListeningHintVisibility::Always, "Always")].into_iter().map(|(key, value, label)| (format!("{id}-{key}"), value, label, "")),
                        selected, on_change)}
                </ConfigSection>
            })}
            <div data-listening-autoplay=""><ConfigSwitch label="Play audio automatically" description="Attempt playback when the question loads. The speaker remains available for replay." checked={props.options.autoplay} on_change={on_autoplay} /></div>
        </ConfigPanel>
    }
}
