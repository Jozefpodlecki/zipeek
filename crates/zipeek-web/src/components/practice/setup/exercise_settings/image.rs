use super::widgets::{ConfigNumericInput, ConfigPanel, ConfigSelect, NumberFieldMarker, PanelMarker, SelectOption};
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
    let on_grid = {
        let action = props.on_action.clone();
        Callback::from(move |value: AttrValue| {
            if let Ok(size) = value.parse::<u8>() { action.emit(PracticeSetupAction::SetImageGridSize(size)); }
        })
    };
    let on_correct = {
        let action = props.on_action.clone();
        Callback::from(move |count: u32| {
            if let Ok(count) = u8::try_from(count) { action.emit(PracticeSetupAction::SetImageCorrectCount(count)); }
        })
    };
    let choices = props.options.choice_count();
    let correct = usize::from(props.options.correct_count);
    html! {
        <ConfigPanel marker={PanelMarker::Image}>
            <div class="grid gap-4 sm:grid-cols-2">
                <ConfigSelect label="Answer grid" selected={props.options.grid_size.to_string()} on_change={on_grid} image_grid={true}
                    options={[("2", "2 × 2 · 4 choices"), ("3", "3 × 3 · 9 choices"), ("4", "4 × 4 · 16 choices")].into_iter().map(|(value, label)| SelectOption { value: value.into(), label: label.into() }).collect::<Vec<_>>()} />
                <ConfigNumericInput label="Correct answers" min={1u32} max={choices.saturating_sub(1).min(8) as u32}
                    value={u32::from(props.options.correct_count)} marker={NumberFieldMarker::ImageCorrectCount} on_change={on_correct} />
            </div>
            <p class="text-sm text-muted">
                {format!("{correct} depicted {}, {} distractors. {}",
                    if correct == 1 { "word" } else { "words" },
                    choices - correct,
                    if correct == 1 { "Single-choice: selecting another answer replaces the first." }
                    else { "Multi-choice: select the depicted words before checking." })}
            </p>
        </ConfigPanel>
    }
}
