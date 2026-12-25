use yew::prelude::*;
use zipeek_exercises::character_hunt::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct HuntTileProps {
    pub index: usize,
    pub tile: Tile,
    pub difficulty: Difficulty,
    pub selected: bool,
    pub incorrect: bool,
    pub hinted: bool,
    pub finished: bool,
    pub on_tap: Callback<MouseEvent>,
}

#[function_component(HuntTile)]
pub fn hunt_tile(props: &HuntTileProps) -> Html {
    let tile = &props.tile;
    let selected = props.selected;
    let incorrect = props.incorrect;
    let hinted = props.hinted;
    let font_class = match props.difficulty {
        Difficulty::Easy => "text-4xl sm:text-6xl",
        Difficulty::Medium => "text-3xl sm:text-5xl",
        Difficulty::Difficult => "text-2xl sm:text-4xl",
        Difficulty::Hardcore => "text-xl sm:text-3xl",
    };
    let state_label = if tile.completed {
        "found"
    } else if tile.filler {
        "not selectable"
    } else if selected {
        "selected"
    } else {
        "available"
    };
    let label = match &tile.pinyin {
        Some(reading) => format!("Hanzi {}, {reading}, {state_label}", tile.character),
        None => format!("Hanzi {}, {state_label}", tile.character),
    };

    let tile_pronunciation = {
        if let Some(reading) = &tile.pinyin {
            html! {
                <span
                    class="max-w-full truncate px-1 text-xs leading-tight text-current sm:text-sm"
                    data-hunt-pinyin=""
                >
                    {reading}
                </span>
            }
        } else {
            Html::default()
        }
    };

    let element_classes_1 = classes!(
        "aspect-square",
        "flex",
        "min-w-0",
        "flex-col",
        "items-center",
        "justify-center",
        "gap-1",
        "rounded-xl",
        "border",
        "font-medium",
        "transition-colors",
        "focus-visible:outline-2",
        "focus-visible:outline-accent",
        if tile.completed {
            "matching-tile--matched"
        } else if tile.filler {
            "border-line bg-raised text-muted opacity-25"
        } else if incorrect {
            "matching-tile--incorrect motion-safe:animate-match-shake"
        } else if selected {
            "matching-tile--selected border-accent bg-brand-action text-white ring-2 ring-accent"
        } else if hinted {
            "border-accent bg-accent-soft text-ink ring-2 ring-accent"
        } else {
            "border-line bg-raised hover:border-accent"
        },
    );
    html! {
        <Button
            pressed={selected.to_string()}
            label={label}
            disabled={tile.completed || tile.filler || props.finished}
            on_click={props.on_tap.clone()}
            class={element_classes_1}
            data={DataAttributes::default().with("data-hunt-tile", props.index.to_string()).with("data-completed", tile.completed.to_string()).with("data-hunt-hinted", hinted.to_string()).with("data-hunt-incorrect", incorrect.to_string())}
        >
            <span
                class={font_class}
                aria-hidden="true"
            >
                {tile.character}
            </span>
            {tile_pronunciation}
        </Button>
    }
}
