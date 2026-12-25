use web_sys::PointerEvent;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CharacterSlotProps {
    pub index: usize,
    pub character: String,
    pub reading: String,
    pub tile: Option<usize>,
    pub disabled: bool,
    pub retry_error: bool,
    pub on_remove: Callback<usize>,
    pub on_pointer_start: Callback<(usize, i32, i32)>,
    pub on_drag_start: Callback<usize>,
    pub on_drag_end: Callback<()>,
    pub on_drop: Callback<usize>,
}

#[function_component(CharacterSlot)]
pub fn character_slot(props: &CharacterSlotProps) -> Html {
    let index = props.index;
    let tile = props.tile;
    let disabled = props.disabled;
    let on_remove = {
        let callback = props.on_remove.clone();
        Callback::from(move |_| callback.emit(index))
    };
    let on_pointer_start = {
        let callback = props.on_pointer_start.clone();
        Callback::from(move |event: PointerEvent| {
            if event.pointer_type() != "mouse" && !disabled {
                if let Some(tile) = tile {
                    callback.emit((tile, event.client_x(), event.client_y()));
                }
            }
        })
    };
    let on_drag_start = {
        let callback = props.on_drag_start.clone();
        Callback::from(move |event: DragEvent| {
            if let Some(tile) = tile {
                if let Some(transfer) = event.data_transfer() {
                    let _ = transfer.set_data("text/plain", &tile.to_string());
                    transfer.set_effect_allowed("move");
                }
                callback.emit(tile);
            }
        })
    };
    let on_drag_end = {
        let callback = props.on_drag_end.clone();
        Callback::from(move |_: DragEvent| callback.emit(()))
    };
    let on_drop = {
        let callback = props.on_drop.clone();
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            event.stop_propagation();
            callback.emit(index);
        })
    };
    let class = if props.retry_error {
        "flex min-h-20 min-w-20 flex-col items-center justify-center rounded-xl border-2 border-line bg-accent-soft text-ink"
    } else {
        "flex min-h-20 min-w-20 flex-col items-center justify-center rounded-xl border-2 border-dashed border-line bg-raised"
    };
    let label = if tile.is_some() {
        format!("Remove character from slot {}", index + 1)
    } else {
        format!("Empty character slot {}", index + 1)
    };
    html! {
        <button
            type="button"
            onclick={on_remove}
            draggable={if tile.is_some() && !disabled { "true" } else { "false" }}
            ondragstart={on_drag_start}
            ondragend={on_drag_end}
            ondragover={Callback::from(|event: DragEvent| event.prevent_default())}
            ondrop={on_drop}
            class={classes!(class, "touch-none", "practice-character-tile")}
            data-character-slot={index.to_string()}
            onpointerdown={on_pointer_start}
            aria-label={label}
            tabindex={if tile.is_some() && !disabled { "0" } else { "-1" }}
        >
            <span
                class="character-builder-hanzi"
                lang="zh-Hans"
            >{props.character.clone()}</span>
            <span
                class="character-builder-reading text-muted"
                lang="zh-Latn"
                data-character-reading=""
            >{props.reading.clone()}</span>
        </button>
    }
}
