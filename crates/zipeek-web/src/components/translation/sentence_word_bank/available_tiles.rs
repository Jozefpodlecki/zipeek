use web_sys::DragEvent;

use super::{BoundaryWordHints, WordBankPresentation};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct AvailableTilesProps {
    pub words: Vec<String>,
    pub order: Vec<usize>,
    pub selected: Vec<usize>,
    pub disabled: bool,
    pub presentation: WordBankPresentation,
    pub boundary_hints: BoundaryWordHints,
    pub on_add: Callback<usize>,
    pub on_remove: Callback<usize>,
    pub dragging: UseStateHandle<Option<usize>>,
    pub target_language: String,
}

#[function_component(AvailableTiles)]
pub(super) fn available_tiles(props: &AvailableTilesProps) -> Html {
    let dragging = props.dragging.clone();
    let on_drop_bank = {
        let dragging = dragging.clone();
        let remove = props.on_remove.clone();
        let disabled = props.disabled;
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            if !disabled {
                if let Some(index) = *dragging {
                    remove.emit(index);
                }
            }
            dragging.set(None);
        })
    };
    let allow_drop = Callback::from(|event: DragEvent| event.prevent_default());
    html! {
            <div
                class="flex flex-col gap-2"
            >
                {if props.presentation == WordBankPresentation::Guided { html! { <p class="text-sm font-semibold">{format!("Available {} tiles", if props.target_language == "zh" { "Chinese" } else { "English" })}</p> } } else { Html::default() }}
                <div
                    data-translation-word-bank=""
                    class="flex min-h-20 flex-wrap gap-2 rounded-xl border border-line bg-surface p-3"
                    ondragover={allow_drop.clone()}
                    ondrop={on_drop_bank}
                >
                    {for props.order.iter().filter(|index| **index < props.words.len() && !props.selected.contains(index)).map(|index| {
                        let index = *index;
                        let is_first = props.boundary_hints.contains_first(index);
                        let is_last = props.boundary_hints.contains_last(index);
                        let add = props.on_add.clone();
                        let dragging_start = dragging.clone();
                        let dragging_end = dragging.clone();
                        let on_add_tile = Callback::from(move |_| add.emit(index));
                        let on_start_drag = Callback::from(move |_: DragEvent| dragging_start.set(Some(index)));
                        let on_end_drag = Callback::from(move |_: DragEvent| dragging_end.set(None));
                        html! {
                            <button
                                key={index}
                                type="button"
                                draggable={(!props.disabled).to_string()}
                                data-bank-tile={index.to_string()}
                                disabled={props.disabled}
                                class={classes!("min-h-11", "rounded-lg", "border", "px-3", "py-2", "font-medium", "shadow-sm", "transition-all", "duration-200", "ease-out", "hover:-translate-y-0.5", "hover:border-brand-action", "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent", if is_first {classes!("border-brand-action", "bg-accent-soft", "text-ink")} else if is_last {classes!("border-brand-action/70", "border-dashed", "bg-brand-action/10", "text-ink")} else {classes!("border-line", "bg-surface")})}
                                aria-label={format!("{}{}", props.words[index], if is_first && is_last {", correct first and last word"} else if is_first {", correct first word"} else if is_last {", correct last word"} else {""})}
                                onclick={on_add_tile}
                                ondragstart={on_start_drag}
                                ondragend={on_end_drag}
                            >
                                {&props.words[index]}
                            </button>
                        }
                    })}
                </div>
            </div>

    }
}
