use std::rc::Rc;

use yew::prelude::*;
use zipeek_core::Word;

use super::character_bank_tile::CharacterBankTile;
use zipeek_exercises::character_builder::reading_for_character;

#[derive(Properties, PartialEq)]
pub struct CharacterBankProps {
    pub bank: Vec<char>,
    pub selected: Vec<usize>,
    pub word: Word,
    pub words: Rc<Vec<Word>>,
    pub disabled: bool,
    pub capacity: usize,
    pub on_add: Callback<usize>,
    pub on_drag_start: Callback<usize>,
    pub on_drag_end: Callback<()>,
    pub on_pointer_start: Callback<(usize, i32, i32)>,
    pub on_drop: Callback<DragEvent>,
}

#[function_component(CharacterBank)]
pub fn character_bank(props: &CharacterBankProps) -> Html {
    let on_drag_over = Callback::from(|event: DragEvent| event.prevent_default());
    html! {
        <div
            class="practice-character-bank border-t border-line pt-4 flex flex-wrap justify-center gap-3"
            role="group"
            aria-label="Available characters"
            data-character-bank=""
            ondragover={on_drag_over}
            ondrop={props.on_drop.clone()}
        >
            {for props.bank.iter().enumerate().map(|(tile, character)| {
                let disabled = props.disabled || props.selected.contains(&tile) || props.selected.len() == props.capacity;
                let reading = reading_for_character(*character, &props.word, &props.words);
                html! {
                    <CharacterBankTile
                        key={tile}
                        tile={tile}
                        character={*character}
                        reading={reading}
                        disabled={disabled}
                        on_add={props.on_add.clone()}
                        on_drag_start={props.on_drag_start.clone()}
                        on_drag_end={props.on_drag_end.clone()}
                        on_pointer_start={props.on_pointer_start.clone()}
                    />
                }
            })}
        </div>
    }
}
