use crate::settings::use_preferences_service;
use web_sys::{DragEvent, KeyboardEvent};
use yew::prelude::*;

use super::{BoundaryWordHints, WordBankPresentation};

#[derive(Properties, PartialEq)]
pub struct AnswerTilesProps {
    pub words: Vec<String>,
    pub pinyin: Vec<String>,
    pub transformation: bool,
    pub exercise_sizing: bool,
    pub target_language: String,
    pub selected: Vec<usize>,
    pub answer_slots: Option<usize>,
    pub group_starts: Vec<usize>,
    pub disabled: bool,
    pub presentation: WordBankPresentation,
    pub boundary_hints: BoundaryWordHints,
    pub on_add: Callback<usize>,
    pub on_remove: Callback<usize>,
    pub on_reorder: Callback<(usize, usize)>,
    pub on_move_to_end: Option<Callback<usize>>,
    pub dragging: UseStateHandle<Option<usize>>,
}

#[function_component(AnswerTiles)]
pub fn answer_tiles(props: &AnswerTilesProps) -> Html {
    let dragging = props.dragging.clone();
    let cap_preferences = use_preferences_service();
    let size_class = if props.exercise_sizing && props.target_language == "zh" {
        cap_preferences.read().exercise_typography().tile()
    } else {
        classes!("text-base")
    };
    let on_drop_answer = {
        let dragging = dragging.clone();
        let selected = props.selected.clone();
        let disabled = props.disabled;
        let add = props.on_add.clone();
        let move_to_end = props.on_move_to_end.clone();
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            if !disabled {
                if let Some(index) = *dragging {
                    if let Some(move_to_end) = &move_to_end {
                        move_to_end.emit(index);
                    } else if !selected.contains(&index) {
                        add.emit(index);
                    }
                }
            }
            dragging.set(None);
        })
    };
    let allow_drop = Callback::from(|event: DragEvent| event.prevent_default());
    let selected_len = props.selected.len();
    html! {
            <div
                class="flex flex-col gap-2"
            >
                {if props.presentation == WordBankPresentation::Guided {
                    html! { <p class="text-sm font-semibold">{format!("Your {} translation", if props.target_language == "zh" { "Chinese" } else { "English" })}</p> }
                } else { Html::default() }}
                <div
                    data-translation-assembly="" data-sentence-transformation-selection={props.transformation.then_some("")} data-sentence-builder-selection={(props.presentation == WordBankPresentation::Builder).then_some("")} role="group" aria-label="Constructed sentence"
                    class="flex min-h-24 flex-wrap items-center gap-2 rounded-xl border border-dashed border-accent/60 bg-surface focus-within:border-accent p-3"
                    ondragover={allow_drop.clone()}
                    ondrop={on_drop_answer}
                >
                    {if props.presentation == WordBankPresentation::Guided { html! { <span class="rounded-md border border-accent bg-accent-soft px-2 py-2 text-xs font-bold text-ink" aria-label="Start of sentence">{"START"}</span> } } else { Html::default() }}
                    {for props.selected.iter().enumerate().filter(|(_, index)| **index < props.words.len()).map(|(position, index)| {
                        let index = *index;
                        let is_first = props.boundary_hints.contains_first(index);
                        let is_last = props.boundary_hints.contains_last(index);
                        let remove = props.on_remove.clone();
                        let reorder = props.on_reorder.clone();
                        let keyboard_reorder = reorder.clone();
                        let dragging_start = dragging.clone();
                        let dragging_drop = dragging.clone();
                        let disabled = props.disabled;
                        let end = position + 1 == selected_len;
                        let move_left = if position > 0 { Some(props.selected[position - 1]) } else { None };
                        let move_right = if position + 1 < selected_len { Some(props.selected[position + 1]) } else { None };
                        let reorder_left = reorder.clone();
                        let reorder_right = reorder.clone();
                        let on_drag_start = Callback::from(move |event: DragEvent| {
                            if let Some(data) = event.data_transfer() { let _ = data.set_data("text/plain", &index.to_string()); }
                            dragging_start.set(Some(index));
                        });
                        let on_drag_end = {
                            let dragging = dragging.clone();
                            Callback::from(move |_: DragEvent| dragging.set(None))
                        };
                        let on_drop = Callback::from(move |event: DragEvent| {
                            event.prevent_default();
                            event.stop_propagation();
                            if !disabled {
                                if let Some(from) = *dragging_drop {
                                    reorder.emit((from, index));
                                }
                            }
                            dragging_drop.set(None);
                        });
                        let on_remove_tile = Callback::from(move |_| remove.emit(index));
                        let on_add_separator = Callback::from(move |_| {
                                            if let Some(target) = move_left { reorder_left.emit((index, target)); }
                                        });
                        let on_add_space = Callback::from(move |_| {
                                            if let Some(next) = move_right { reorder_right.emit((next, index)); }
                                        });
                        let minimal = props.presentation == WordBankPresentation::Compact;
                        let keyboard_selected = props.selected.clone();
                        let on_keyboard_reorder = Callback::from(move |event: KeyboardEvent| {
                            let target = match event.key().as_str() {
                                "ArrowLeft" if position > 0 => Some(keyboard_selected[position - 1]),
                                "ArrowRight" if position + 1 < keyboard_selected.len() => Some(keyboard_selected[position + 1]),
                                _ => None,
                            };
                            if !disabled {
                                if let Some(target) = target {
                                    event.prevent_default();
                                    if event.key() == "ArrowLeft" {
                                        keyboard_reorder.emit((index, target));
                                    } else {
                                        keyboard_reorder.emit((target, index));
                                    }
                                }
                            }
                        });
                        let element_classes_1 = classes!(
                                            "min-h-11",
                                            "rounded-lg",
                                            "border",
                                            "px-3",
                                            "py-2",
                                            "font-medium",
                                            "focus-visible:outline-2",
                                            "focus-visible:outline-offset-2",
                                            "focus-visible:outline-accent",
                                            if is_first {classes!("border-brand-action", "bg-accent-soft", "text-ink")}
                                            else if is_last {classes!("border-brand-action/70", "border-dashed", "bg-brand-action/10", "text-ink")}
                                            else if end && props.presentation == WordBankPresentation::Guided {classes!("border-emerald-600")} else {classes!("border-line", "bg-surface")},
                                            "transition-all", "duration-200", "ease-out",
                                        );
                        html! {
                            <div
                                key={index}
                                class={classes!("flex", "items-center", "gap-1", props.group_starts.contains(&position).then_some("ml-3"))}
                                data-assembly-group-start={props.group_starts.contains(&position).then_some("")}
                            >
                                <button
                                    type="button"
                                    draggable={(!props.disabled).to_string()}
                                    data-answer-tile={index.to_string()} data-transformation-selected-tile={props.transformation.then(|| index.to_string())} data-transformation-tile-position={props.transformation.then(|| position.to_string())}
                                    disabled={props.disabled}
                                    class={element_classes_1}
                                    aria-label={format!("Remove {} from answer{}", props.words[index], if is_first && is_last {", correct first and last word"} else if is_first {", correct first word"} else if is_last {", correct last word"} else {""})}
                                    onclick={on_remove_tile}
                                    aria-keyshortcuts="ArrowLeft ArrowRight"
                                    onkeydown={on_keyboard_reorder}
                                    ondragstart={on_drag_start}
                                    ondragend={on_drag_end}
                                    ondragover={allow_drop.clone()}
                                    ondrop={on_drop}
                                >
                                    <span class={size_class.clone()}>{&props.words[index]}</span>
                                    if let Some(pinyin) = props.pinyin.get(index).filter(|p| !p.is_empty()) { <span lang="zh-Latn" class="block text-xs text-muted">{pinyin}</span> }
                                </button>
                                {if minimal { Html::default() } else { html! { <div class="flex flex-col gap-1">
                                    <button
                                        type="button"
                                        data-tile-move-left={index.to_string()}
                                        class="rounded border border-line px-2 text-xs disabled:opacity-40"
                                        disabled={props.disabled || move_left.is_none()}
                                        aria-label={format!("Move {} left", props.words[index])}
                                        onclick={on_add_separator}
                                    >
                                        {html! { <yew_icons::Icon data={yew_icons::IconData::LUCIDE_CHEVRON_LEFT} width="15" height="15" /> }}
                                    </button>
                                    <button
                                        type="button"
                                        data-tile-move-right={index.to_string()}
                                        class="rounded border border-line px-2 text-xs disabled:opacity-40"
                                        disabled={props.disabled || move_right.is_none()}
                                        aria-label={format!("Move {} right", props.words[index])}
                                        onclick={on_add_space}
                                    >
                                        {html! { <yew_icons::Icon data={yew_icons::IconData::LUCIDE_CHEVRON_RIGHT} width="15" height="15" /> }}
                                    </button>
                                </div> } } }
                            </div>
                        }
                    })}
                    if let Some(slots) = props.answer_slots {
                        {for (selected_len..slots).map(|position| html! {
                            <span key={format!("slot-{position}")} data-assembly-empty-slot="" aria-hidden="true"
                                data-assembly-group-start={props.group_starts.contains(&position).then_some("")}
                                class={classes!("size-11", "shrink-0", "rounded-lg", "border", "border-dashed", "border-line", "bg-raised/40", props.group_starts.contains(&position).then_some("ml-3"))} />
                        })}
                    }
                    {if props.presentation == WordBankPresentation::Guided { html! { <span class="rounded-md border border-emerald-600 bg-emerald-50 px-2 py-2 text-xs font-bold text-emerald-800" aria-label="End of sentence">{"END"}</span> } } else { Html::default() }}
                </div>
                {if props.presentation == WordBankPresentation::Guided { html! { <p class="text-xs text-muted">{"Select words in order. Drag tiles or use the arrow buttons to reorder; select an answer word to return it."}</p> } } else { Html::default() }}
            </div>
    }
}
