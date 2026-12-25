use web_sys::PointerEvent;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CharacterBankTileProps {
    pub tile: usize,
    pub character: char,
    pub reading: String,
    pub disabled: bool,
    pub on_add: Callback<usize>,
    pub on_drag_start: Callback<usize>,
    pub on_drag_end: Callback<()>,
    pub on_pointer_start: Callback<(usize, i32, i32)>,
}

#[function_component(CharacterBankTile)]
pub fn character_bank_tile(props: &CharacterBankTileProps) -> Html {
    let tile = props.tile;
    let disabled = props.disabled;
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
            class="practice-character-tile touch-none min-h-20 min-w-20 flex flex-col items-center justify-center rounded-xl border border-line bg-raised disabled:opacity-30"
            lang="zh-Hans"
        >
            <span
                class="character-builder-hanzi"
                lang="zh-Hans"
            >{props.character}</span>
            <span
                class="character-builder-reading text-muted"
                lang="zh-Latn"
                data-character-reading=""
            >{props.reading.clone()}</span>
        </button>
    }
}
