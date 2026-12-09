use zipeek_ui::typography::Typography;
use crate::settings::use_preferences_service;
use web_sys::DragEvent;

use super::{BoundaryWordHints, WordBankPresentation};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AvailableTilesProps {
    pub words: Vec<String>,
    pub pinyin: Vec<String>,
    pub transformation: bool,
    pub exercise_sizing: bool,
    pub order: Vec<usize>,
    pub selected: Vec<usize>,
    pub disabled: bool,
    #[prop_or_default]
    pub at_capacity: bool,
    pub presentation: WordBankPresentation,
    pub boundary_hints: BoundaryWordHints,
    pub on_add: Callback<usize>,
    pub on_remove: Callback<usize>,
    pub dragging: UseStateHandle<Option<usize>>,
    pub target_language: String,
}

#[function_component(AvailableTiles)]
pub fn available_tiles(props: &AvailableTilesProps) -> Html {
    let dragging = props.dragging.clone();
    let cap_preferences = use_preferences_service();
    let size_class = if props.exercise_sizing && props.target_language == "zh" {
        cap_preferences.exercise_typography().tile()
    } else {
        classes!("text-base")
    };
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
                {if props.presentation == WordBankPresentation::Guided { html! { <p class={Typography::SmallHeading.class()}>{format!("Available {} tiles", if props.target_language == "zh" { "Chinese" } else { "English" })}</p> } } else { Html::default() }}
                <div
                    data-translation-word-bank="" data-transformation-word-bank={props.transformation.then_some("")} role="group" aria-label={if props.presentation == WordBankPresentation::Builder { "Available Chinese phrase tiles" } else { "Available word tiles" }}
                    class="flex min-h-20 flex-wrap gap-2 rounded-xl border border-line bg-surface p-3"
                    ondragover={allow_drop.clone()}
                    ondrop={on_drop_bank}
                >
                    {for props.order.iter().filter(|index| **index < props.words.len() && (props.transformation || props.presentation == WordBankPresentation::Builder || !props.selected.contains(index))).map(|index| {
                        let index = *index;
                        let used = props.selected.contains(&index);
                        let is_first = props.boundary_hints.contains_first(index);
                        let is_last = props.boundary_hints.contains_last(index);
                        let add = props.on_add.clone();
                        let dragging_start = dragging.clone();
                        let dragging_end = dragging.clone();
                        let on_add_tile = Callback::from(move |_| add.emit(index));
                        let on_start_drag = Callback::from(move |event: DragEvent| {
                            if let Some(data) = event.data_transfer() { let _ = data.set_data("text/plain", &index.to_string()); }
                            dragging_start.set(Some(index));
                        });
                        let on_end_drag = Callback::from(move |_: DragEvent| dragging_end.set(None));
                        html! {
                            <button
                                key={index}
                                type="button"
                                draggable={(!props.disabled && !props.at_capacity && !used).to_string()}
                                data-bank-tile={index.to_string()} data-transformation-bank-tile={props.transformation.then(|| index.to_string())} aria-hidden={used.then_some("true")}
                                disabled={props.disabled || props.at_capacity || used}
                                class={classes!("min-h-11", "rounded-lg", "border", "px-3", "py-2", "font-medium", "shadow-sm", "transition-all", "duration-200", "ease-out", "hover:-translate-y-0.5", "hover:border-brand-action", "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent", if used { "opacity-25" } else { "" }, if is_first {classes!("border-brand-action", "bg-accent-soft", "text-ink")} else if is_last {classes!("border-brand-action/70", "border-dashed", "bg-brand-action/10", "text-ink")} else {classes!("border-line", "bg-surface")})}
                                aria-label={format!("{}{}{}", if props.presentation == WordBankPresentation::Builder || props.transformation { "Add " } else { "" }, props.words[index], if is_first && is_last {", correct first and last word"} else if is_first {", correct first word"} else if is_last {", correct last word"} else {""})}
                                onclick={on_add_tile}
                                ondragstart={on_start_drag}
                                ondragend={on_end_drag}
                            >
                                <span class={size_class.clone()}>{&props.words[index]}</span>
                                    if let Some(pinyin) = props.pinyin.get(index).filter(|p| !p.is_empty()) { <span lang="zh-Latn" class="block text-xs text-muted">{pinyin}</span> }
                            </button>
                        }
                    })}
                </div>
            </div>

    }
}
