use yew::prelude::*;
use zipeek_exercises::character_hunt::Difficulty;

use super::{context::use_hunt_session, tile::HuntTile};

#[function_component(HuntBoard)]
pub fn hunt_board() -> Html {
    let context = use_hunt_session();
    let Some(board) = context.board() else {
        return Html::default();
    };
    let columns = match context.difficulty() {
        Difficulty::Easy => "grid-cols-2",
        Difficulty::Medium => "grid-cols-3",
        Difficulty::Difficult => "grid-cols-4",
        Difficulty::Hardcore => "grid-cols-5",
    };

    let element_classes_1 = classes!(
        "grid",
        columns,
        "w-full",
        "max-w-[min(100%,42dvh)]",
        "gap-2",
        "sm:gap-3",
    );
    html! {
        <div
            class="flex w-full flex-col items-center"
        >
        <div
            class={element_classes_1}
            role="group"
            aria-label={format!("Character Hunt {} by {} board, {} of {} words found", context.difficulty().size(), context.difficulty().size(), board.found.len(), board.total_words())}
            data-hunt-grid-size={context.difficulty().size().to_string()}
        >
            {for board.tiles.iter().enumerate().map(|(index, tile)| {
                let on_tap = {
                    let context = context.clone();
                    Callback::from(move |_: MouseEvent| context.select_tile(index))
                };
                html! {
                    <HuntTile
                        key={index}
                        index={index}
                        tile={tile.clone()}
                        difficulty={context.difficulty()}
                        selection_order={board.selected.iter().position(|tile| *tile == index).map(|position| position + 1)}
                        incorrect={context.incorrect(index)}
                        hint_order={context.hint_order(index)}
                        finished={board.complete()}
                        {on_tap}
                    />
                }
            })}
        </div>
        </div>
    }
}
