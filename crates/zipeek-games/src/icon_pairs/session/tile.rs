use yew::prelude::*;
use yew_icons::Icon;

use super::super::config::FontSize;
use super::super::round::{Candidate, Tile};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TileState {
    Available,
    Selected,
    Incorrect,
    Matched,
}

#[derive(Properties, PartialEq)]
pub struct GameTileProps {
    pub tile: Tile,
    pub candidate: Candidate,
    pub state: TileState,
    pub show_pinyin: bool,
    pub font: FontSize,
    pub disabled: bool,
    pub on_choose: Callback<Tile>,
}

#[function_component(GameTile)]
pub fn game_tile(props: &GameTileProps) -> Html {
    let tile = props.tile;
    let word = props.candidate.association;
    let onclick = props.on_choose.reform(move |_: MouseEvent| tile);
    let matched = props.state == TileState::Matched;
    let selected = props.state == TileState::Selected;
    let state_class = match props.state {
        TileState::Available => "border-line bg-surface hover:border-accent hover:bg-raised",
        TileState::Selected => {
            "matching-tile--selected border-accent bg-accent-soft ring-2 ring-accent"
        }
        TileState::Incorrect => "matching-tile--incorrect motion-safe:animate-match-shake",
        TileState::Matched => "matching-tile--matched",
    };
    let class = format!(
        "flex min-h-20 min-w-0 flex-col items-center justify-center gap-1 rounded-xl border px-2 py-3 transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent sm:min-h-24 {state_class}"
    );
    let label = if tile.icon {
        format!(
            "{} icon",
            word.icon_key
                .split_once(':')
                .map_or(word.icon_key, |(_, name)| name)
                .replace('-', " ")
        )
    } else if props.show_pinyin {
        format!("{} {}", word.hanzi, props.candidate.reading)
    } else {
        word.hanzi.to_owned()
    };
    html! {
        <button type="button" {class} data-icon-pairs-tile=""
            data-icon-choice={tile.icon.then(|| tile.word_index.to_string())}
            data-hanzi-choice={(!tile.icon).then(|| tile.word_index.to_string())}
            data-icon-pairs-incorrect={(props.state == TileState::Incorrect).to_string()}
            data-icon-pairs-matched={matched.to_string()}
            aria-label={label} aria-pressed={selected.to_string()} disabled={props.disabled} {onclick}>
            if tile.icon {
                <Icon data={word.icon} width="38px" height="38px" />
            } else {
                <span lang="zh-Hans" class={format!("max-w-full break-words text-center font-semibold leading-tight {}", props.font.classes())}>{word.hanzi}</span>
                if props.show_pinyin {
                    <span data-icon-pairs-pinyin="" class="max-w-full break-words text-center text-xs leading-tight sm:text-sm">{&props.candidate.reading}</span>
                }
            }
        </button>
    }
}
