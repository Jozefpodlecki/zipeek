use web_sys::HtmlInputElement;
use web_sys::HtmlSelectElement;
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
        Callback::from(move |event: Event| {
            let input: HtmlSelectElement = event.target_unchecked_into();
            if let Ok(size) = input.value().parse::<u8>() {
                action.emit(PracticeSetupAction::SetImageGridSize(size));
            }
        })
    };
    let on_correct = {
        let action = props.on_action.clone();
        Callback::from(move |event: Event| {
            let input: HtmlInputElement = event.target_unchecked_into();
            if let Ok(count) = input.value().parse::<u8>() {
                action.emit(PracticeSetupAction::SetImageCorrectCount(count));
            }
        })
    };
    let choices = props.options.choice_count();
    let correct = usize::from(props.options.correct_count);
    html! {
        <section role="tabpanel" data-image-vocabulary-settings="" class="space-y-5 rounded-2xl border border-line bg-surface p-5">
            <h3 class="text-lg font-semibold text-ink">{"Picture vocabulary"}</h3>
            <div class="grid gap-4 sm:grid-cols-2">
                <label class="block space-y-2 text-sm font-semibold text-ink">
                    <span>{"Answer grid"}</span>
                    <select value={props.options.grid_size.to_string()} onchange={on_grid}
                        class="min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-ink"
                        data-image-grid-size="">
                        <option value="2">{"2 × 2 · 4 choices"}</option>
                        <option value="3">{"3 × 3 · 9 choices"}</option>
                        <option value="4">{"4 × 4 · 16 choices"}</option>
                    </select>
                </label>
                <label class="block space-y-2 text-sm font-semibold text-ink">
                    <span>{"Correct answers"}</span>
                    <input type="number" min="1" max={choices.saturating_sub(1).min(8).to_string()}
                        value={props.options.correct_count.to_string()} onchange={on_correct}
                        class="min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-ink"
                        data-image-correct-count="" />
                </label>
            </div>
            <p class="text-sm text-muted">
                {format!("{correct} depicted {}, {} distractors. {}",
                    if correct == 1 { "word" } else { "words" },
                    choices - correct,
                    if correct == 1 { "Single-choice: selecting another answer replaces the first." }
                    else { "Multi-choice: select the depicted words before checking." })}
            </p>
        </section>
    }
}
