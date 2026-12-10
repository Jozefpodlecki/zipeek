use zipeek_exercises::character_builder::{BuilderAction, BuilderPhase};
use zipeek_exercises::character_builder::{assembled_answer, reading_for_character};
use super::{
    character_slot::CharacterSlot,
    drag::PointerDrag,
    state::BuilderState,
    timing::ClickSuppression,
};
use crate::platform::performance_clock::use_performance_clock;
use std::{cell::RefCell, rc::Rc};
use yew::prelude::*;
use zipeek_core::Word;

#[derive(Properties, PartialEq)]
pub struct SelectedCharactersProps {
    pub state: UseReducerHandle<BuilderState>,
    pub bank: Vec<char>,
    pub word: Word,
    pub words: Rc<Vec<Word>>,
    pub dragged_tile: UseStateHandle<Option<usize>>,
    pub pointer_drag: Rc<RefCell<Option<PointerDrag>>>,
    pub suppress_click: Rc<RefCell<ClickSuppression>>,
    pub on_drop: Callback<DragEvent>,
}

#[function_component(SelectedCharacters)]
pub fn selected_characters(props: &SelectedCharactersProps) -> Html {
    let capacity = props.word.simplified.chars().count();
    let clock = use_performance_clock();
    let assembled = assembled_answer(&props.bank, &props.state.selection).unwrap_or_default();
    let disabled = props.state.reviewed() || props.state.phase == BuilderPhase::RetryDelay;
    let retry_error = props.state.phase == BuilderPhase::RetryDelay;
    let on_remove = {
        let state = props.state.clone();
        let suppress_click = props.suppress_click.clone();
        let clock = clock.clone();
        Callback::from(move |slot: usize| {
            if !disabled
                && !suppress_click.borrow().is_active(&clock)
                && slot < state.selection.len()
            {
                state.dispatch(BuilderAction::Remove(slot));
            }
        })
    };
    let on_pointer_start = {
        let pointer_drag = props.pointer_drag.clone();
        Callback::from(move |(tile, start_x, start_y): (usize, i32, i32)| {
            *pointer_drag.borrow_mut() = Some(PointerDrag {
                tile,
                start_x,
                start_y,
                was_placed: true,
            });
        })
    };
    let on_drag_start = {
        let dragged_tile = props.dragged_tile.clone();
        Callback::from(move |tile: usize| dragged_tile.set(Some(tile)))
    };
    let on_drag_end = {
        let dragged_tile = props.dragged_tile.clone();
        Callback::from(move |(): ()| dragged_tile.set(None))
    };
    let on_drop_slot = {
        let state = props.state.clone();
        let dragged_tile = props.dragged_tile.clone();
        let suppress_click = props.suppress_click.clone();
        let clock = clock.clone();
        let available = props.bank.len();
        Callback::from(move |slot: usize| {
            if state.editable() {
                if let Some(tile) = *dragged_tile {
                    if tile < available {
                        state.dispatch(BuilderAction::Place {
                            tile,
                            available,
                            capacity,
                            slot,
                        });
                        suppress_click.borrow_mut().start(&clock);
                    }
                }
            }
            dragged_tile.set(None);
        })
    };
    let slots = assembled.chars().collect::<Vec<_>>();
    html! {
        <div role="group" aria-label="Selected characters" class="flex flex-wrap items-center justify-center gap-3"
            ondragover={Callback::from(|event: DragEvent| event.prevent_default())}
            ondrop={props.on_drop.clone()}>
            {for (0..capacity).map(|index| {
                let character = slots.get(index).copied();
                let reading = character.map(|ch| reading_for_character(ch, &props.word, &props.words)).unwrap_or_default();
                html! {
                    <CharacterSlot
                        key={index}
                        index={index}
                        character={character.map(|ch| ch.to_string()).unwrap_or_default()}
                        reading={reading}
                        tile={props.state.selection.get(index).copied()}
                        disabled={disabled}
                        retry_error={retry_error}
                        on_remove={on_remove.clone()}
                        on_pointer_start={on_pointer_start.clone()}
                        on_drag_start={on_drag_start.clone()}
                        on_drag_end={on_drag_end.clone()}
                        on_drop={on_drop_slot.clone()}
                    />
                }
            })}
        </div>
    }
}
