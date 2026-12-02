use super::widgets::{ButtonMarker, ConfigButton, ConfigLayout, ConfigNumberPicker, ConfigOptionGroup, ConfigPanel, ConfigSection, PanelMarker};
use yew::prelude::*;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use crate::reducers::practice_setup_flow::PracticeSetupAction;

#[derive(Properties, PartialEq)]
pub(super) struct Props {
    pub options: ImageVocabularyOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(ImageSettings)]
pub(super) fn image_settings(props: &Props) -> Html {
    let on_change = props.on_action.reform(PracticeSetupAction::SetImageCorrectCount);
    html! {
        <ConfigPanel marker={PanelMarker::Image}>
            <ConfigSection label="Answer grid">
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for (2u8..=4).map(|size| {
                        let on_select = props.on_action.reform(move |()| PracticeSetupAction::SetImageGridSize(size));
                        html! { <ConfigButton key={size} id={size.to_string()} label={format!("{size} × {size}")} compact={true} marker={ButtonMarker::ImageGrid} selected={props.options.grid_size == size} {on_select}/> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            <ConfigNumberPicker label="Correct answers" min={1u8} max={(props.options.choice_count()-1).min(4) as u8} selected={props.options.correct_count} marker={ButtonMarker::ImageCorrect} {on_change}/>
        </ConfigPanel>
    }
}
