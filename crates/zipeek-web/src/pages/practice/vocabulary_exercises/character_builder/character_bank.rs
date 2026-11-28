use web_sys::PointerEvent;
use yew::prelude::*;
use zipeek_core::Word;

use super::super::character::reading_for_character;

#[derive(Properties, PartialEq)]
pub(super) struct CharacterBankProps {
    pub bank: Vec<char>,
    pub selected: Vec<usize>,
    pub word: Word,
    pub words: Vec<Word>,
    pub disabled: bool,
    pub capacity: usize,
    pub on_add: Callback<usize>,
    pub on_drag_start: Callback<usize>,
    pub on_drag_end: Callback<()>,
    pub on_pointer_start: Callback<(usize, i32, i32)>,
    pub on_drop: Callback<DragEvent>,
}

#[function_component(CharacterBank)]
pub(super) fn character_bank(props: &CharacterBankProps) -> Html {
    let on_drag_over = Callback::from(|event: DragEvent| event.prevent_default());
    html! {
        <div class="border-t border-line pt-4 flex flex-wrap justify-center gap-3" role="group" aria-label="Available characters" data-character-bank="" ondragover={on_drag_over} ondrop={props.on_drop.clone()}>
            {for props.bank.iter().enumerate().map(|(tile, character)| {
                let disabled = props.disabled || props.selected.contains(&tile) || props.selected.len() == props.capacity;
                let reading = reading_for_character(*character, &props.word, &props.words);
                let on_add = {
                    let callback = props.on_add.clone();
                    Callback::from(move |_: MouseEvent| callback.emit(tile))
                };
                let on_pointer_start = {
                    let callback = props.on_pointer_start.clone();
                    Callback::from(move |event: PointerEvent| {
                        if event.pointer_type() != "mouse" && !disabled {
                            callback.emit((tile, event.client_x(), event.client_y()));
                        }
                    })
                };
                let on_drag_start = {
                    let callback = props.on_drag_start.clone();
                    Callback::from(move |event: DragEvent| {
                        if let Some(transfer) = event.data_transfer() {
                            let _ = transfer.set_data("text/plain", &tile.to_string());
                            transfer.set_effect_allowed("move");
                        }
                        callback.emit(tile);
                    })
                };
                let on_drag_end = {
                    let callback = props.on_drag_end.clone();
                    Callback::from(move |_: DragEvent| callback.emit(()))
                };
                html! {
                    <button
                        type="button"
                        disabled={disabled}
                        onclick={on_add}
                        draggable="true"
                        ondragstart={on_drag_start}
                        ondragend={on_drag_end}
                        onpointerdown={on_pointer_start}
                        class="touch-none min-h-20 min-w-20 flex flex-col items-center justify-center rounded-xl border border-line bg-raised disabled:opacity-30"
                        lang="zh-Hans"
                    >
                        <span class="character-builder-hanzi" lang="zh-Hans">{character}</span>
                        <span class="character-builder-reading text-muted" lang="zh-Latn" data-character-reading="">{reading}</span>
                    </button>
                }
            })}
        </div>
    }
}
