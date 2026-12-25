use yew::prelude::*;

use super::super::config::GameConfig;
use super::super::round::*;
use super::tile::*;

#[derive(Properties, PartialEq)]
pub struct BoardProps {
    pub round: Round,
    pub config: GameConfig,
    pub disabled: bool,
    pub on_choose: Callback<Tile>,
}

#[function_component(Board)]
pub fn board(props: &BoardProps) -> Html {
    let columns = if props.round.words().len() == 12 {
        "grid-cols-3 sm:grid-cols-4 lg:grid-cols-6"
    } else {
        "grid-cols-2 sm:grid-cols-4"
    };
    let class = format!("grid w-full min-w-0 gap-2 sm:gap-3 {columns}");
    let tiles = props.round.tiles().iter().copied().map(|tile| {
        let candidate = props.round.words()[tile.word_index].clone();
        let state = if props.round.failed(tile.word_index) {
            TileState::Failed
        } else if props.round.matched(tile.word_index) {
            TileState::Matched
        } else {
            match props.round.selection() {
                Selection::Selected(selected) if selected == tile => TileState::Selected,
                Selection::Incorrect { first, second, .. } if first == tile || second == tile => TileState::Incorrect,
                _ if props.round.hinted(tile.word_index) => TileState::Hinted,
                _ => TileState::Available,
            }
        };
        let key = format!("{}-{}", tile.word_index, tile.icon);
        html! {
            <GameTile
                {key}
                {tile}
                {candidate}
                {state}
                show_pinyin={props.config.pinyin}
                font={props.config.font}
                disabled={props.disabled}
                on_choose={props.on_choose.clone()}
            />
        }
    }).collect::<Html>();
    html! {
        <div
            {class}
            role="group"
            aria-label="Mixed icon and Chinese word tiles"
        >
            {tiles}
        </div>
    }
}
