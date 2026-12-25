use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use super::state::HuntTarget;

#[derive(Properties, PartialEq)]
pub struct HuntBoardProps {
    pub targets: Vec<HuntTarget>,
    pub round: usize,
    pub incorrect_tile: Option<usize>,
    pub on_select: Callback<usize>,
}

#[function_component(HuntBoard)]
pub fn hunt_board(props: &HuntBoardProps) -> Html {
    let target = &props.targets[props.round % props.targets.len()];
    let feedback = if props.incorrect_tile.is_some() {
        "Not quite. Try another character."
    } else {
        ""
    };

    html! {
        <div class="mt-3 rounded-2xl border border-line bg-raised/90 p-3 sm:p-4">
            <div class="flex items-center justify-center gap-2 text-sm font-semibold text-ink">
                <Icon
                    data={IconData::LUCIDE_GAMEPAD_2}
                    width="18px"
                    height="18px"
                />
                <span>{"While you wait: Character Hunt"}</span>
            </div>
            <p class="mt-2 text-center text-sm text-muted">
                {"Find the character for "}
                <strong class="text-ink">{format!("{} · {}", target.pinyin, target.meaning)}</strong>
            </p>
            <div
                class="mt-3 grid grid-cols-4 gap-2"
                role="group"
                aria-label="Choose the matching Chinese character"
            >
                {for props.targets.iter().enumerate().map(|(index, word)| {
                    html! {
                        <HuntTile
                            key={index}
                            index={index}
                            hanzi={word.hanzi.clone()}
                            incorrect={props.incorrect_tile == Some(index)}
                            on_select={props.on_select.clone()}
                        />
                    }
                })}
            </div>
            <p
                class="mt-2 min-h-5 text-center text-xs text-muted"
                aria-live="polite"
                data-character-hunt-feedback=""
            >
                {feedback}
            </p>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct HuntTileProps {
    index: usize,
    hanzi: String,
    incorrect: bool,
    on_select: Callback<usize>,
}

#[function_component(HuntTile)]
fn hunt_tile(props: &HuntTileProps) -> Html {
    let onclick = {
        let on_select = props.on_select.clone();
        let index = props.index;
        Callback::from(move |_: MouseEvent| on_select.emit(index))
    };
    let class_name = classes!(
        "flex",
        "min-h-11",
        "items-center",
        "justify-center",
        "rounded-xl",
        "border",
        "text-lg",
        "font-semibold",
        "transition-colors",
        "sm:min-h-12",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        "focus-visible:outline-accent",
        if props.incorrect {
            "border-practice-incorrect bg-practice-incorrect/15 text-ink"
        } else {
            "border-line bg-surface text-ink hover:border-accent hover:bg-surface/80"
        }
    );
    html! {
        <Button
            class={class_name}
            on_click={onclick}
            label={format!("Select {}", props.hanzi)}
            data={DataAttributes::default().with("data-character-hunt-tile", "")}
        >
            <>{&props.hanzi}</>
        </Button>
    }
}
