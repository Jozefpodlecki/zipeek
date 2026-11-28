use super::super::character::{assembled_answer, reading_for_character};
use super::{
    drag::PointerDrag,
    reducer::BuilderAction,
    state::{BuilderPhase, BuilderState},
};
use std::{cell::RefCell, rc::Rc};
use web_sys::PointerEvent;
use yew::prelude::*;
use zipeek_core::Word;

#[derive(Properties, PartialEq)]
pub(super) struct SelectedCharactersProps {
    pub state: UseReducerHandle<BuilderState>,
    pub bank: Vec<char>,
    pub word: Word,
    pub words: Vec<Word>,
    pub dragged_tile: UseStateHandle<Option<usize>>,
    pub pointer_drag: Rc<RefCell<Option<PointerDrag>>>,
    pub suppress_click: Rc<RefCell<f64>>,
    pub on_drop: Callback<DragEvent>,
}

#[function_component(SelectedCharacters)]
pub(super) fn selected_characters(props: &SelectedCharactersProps) -> Html {
    let state = &props.state;
    let bank = &props.bank;
    let dragged_tile = &props.dragged_tile;
    let pointer_drag = &props.pointer_drag;
    let suppress_click = &props.suppress_click;
    let capacity = props.word.simplified.chars().count();
    let assembled = assembled_answer(bank, &state.selection).unwrap_or_default();
    let reviewed = state.reviewed();
    let auto_error = state.phase == BuilderPhase::RetryDelay;
    let on_drag_over = Callback::from(|event: DragEvent| event.prevent_default());
    let slot_class = if auto_error {
        "flex min-h-20 min-w-20 flex-col items-center justify-center rounded-xl border-2 border-line bg-accent-soft text-ink"
    } else {
        "flex min-h-20 min-w-20 flex-col items-center justify-center rounded-xl border-2 border-dashed border-line bg-raised"
    };
    html! {
            <div role="group" aria-label="Selected characters" class="flex flex-wrap items-center justify-center gap-3" ondragover={on_drag_over.clone()} ondrop={props.on_drop.clone()}>
                {for (0..capacity).map(|slot| {
                    let state = state.clone();
                    let character = assembled.chars().nth(slot).map(|ch| ch.to_string()).unwrap_or_default();
                    let reading = character.chars().next().map(|ch| reading_for_character(ch, &props.word, &props.words)).unwrap_or_default();
                    let disabled = reviewed || auto_error;
                    let tile_in_slot = state.selection.get(slot).copied();
                    let pointer_drag = pointer_drag.clone();
                    let suppress_click_for_remove = suppress_click.clone();
                    let state_for_remove = state.clone();
                    let on_remove = Callback::from(move |_| {
                        if disabled || js_sys::Date::now() < *suppress_click_for_remove.borrow() || slot >= state_for_remove.selection.len() {
                            return;
                        }
                        state_for_remove.dispatch(BuilderAction::Remove(slot));
                    });
                    let on_pointer_start = Callback::from(move |event: PointerEvent| {
                        if event.pointer_type() != "mouse" && !disabled {
                            if let Some(tile) = tile_in_slot {
                                *pointer_drag.borrow_mut() = Some(PointerDrag {
                                    tile,
                                    start_x: event.client_x(),
                                    start_y: event.client_y(),
                                    was_placed: true,
                                });
                            }
                        }
                    });
                    let dragged = dragged_tile.clone();
                    let on_drag_start = Callback::from(move |event: DragEvent| {
                        if let Some(tile) = tile_in_slot {
                            if let Some(transfer) = event.data_transfer() {
                                let _ = transfer.set_data("text/plain", &tile.to_string());
                                transfer.set_effect_allowed("move");
                            }
                            dragged.set(Some(tile));
                        }
                    });
                    let dragged = dragged_tile.clone();
                    let on_drag_end = Callback::from(move |_: DragEvent| dragged.set(None));
                    let dragged = dragged_tile.clone();
                    let bank_len = bank.len();
                    let state_for_drop = state.clone();
                    let suppress_click_for_drop = suppress_click.clone();
                    let on_drop_slot = Callback::from(move |event: DragEvent| {
                        event.prevent_default();
                        event.stop_propagation();
                        if state_for_drop.editable() {
                            if let Some(tile) = *dragged {
                                if tile < bank_len {
                                    state_for_drop.dispatch(BuilderAction::Place { tile, available: bank_len, capacity, slot });
                                    *suppress_click_for_drop.borrow_mut() = js_sys::Date::now() + 350.0;
                                }
                            }
                        }
                        dragged.set(None);
                    });
                    html! {
                        <button
                            type="button"
                            onclick={on_remove}
                            draggable={if tile_in_slot.is_some() && !disabled { "true" } else { "false" }}
                            ondragstart={on_drag_start}
                            ondragend={on_drag_end}
                            ondragover={on_drag_over.clone()}
                            ondrop={on_drop_slot}
                            class={classes!(slot_class, "touch-none")}
                            data-character-slot={slot.to_string()}
                            onpointerdown={on_pointer_start}
                            aria-label={if tile_in_slot.is_some() { format!("Remove character from slot {}", slot + 1) } else { format!("Empty character slot {}", slot + 1) }}
                            tabindex={if tile_in_slot.is_some() && !disabled { "0" } else { "-1" }}
                        >
                            <span class="character-builder-hanzi" lang="zh-Hans">{character}</span>
                            <span class="character-builder-reading text-muted" lang="zh-Latn" data-character-reading="">{reading}</span>
                        </button>
                    }
                })}
            </div>
    }
}
