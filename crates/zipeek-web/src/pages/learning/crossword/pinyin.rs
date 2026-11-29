use web_sys::Document;

use gloo::timers::callback::Timeout;
use std::collections::BTreeSet;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::crossword::PinyinTile;

use super::pinyin_matches::PinyinMatches;
use super::state::{CrosswordAction, CrosswordState};
use crate::components::events::KeyboardShortcut;

enum PinyinShortcut {
    Letter(char),
}

impl PinyinShortcut {
    fn parse(shortcut: &KeyboardShortcut<'_>) -> Option<Self> {
        Self::parse_key(&shortcut.key())
    }

    fn parse_key(key: &str) -> Option<Self> {
        let mut characters = key.chars();
        let letter = characters.next()?;
        if characters.next().is_some() || !letter.is_ascii_alphabetic() {
            return None;
        }
        Some(Self::Letter(letter.to_ascii_lowercase()))
    }
}

pub(super) struct PinyinController {
    pub query: UseStateHandle<String>,
    pub input_ref: NodeRef,
    pub on_input: Callback<InputEvent>,
    pub on_key: Callback<KeyboardEvent>,
    pub matches: Vec<PinyinTile>,
}

#[hook]
pub(super) fn use_crossword_pinyin(
    session: UseReducerHandle<CrosswordState>,
    document: Document,
) -> PinyinController {
    let pinyin_input = use_state(String::new);
    let pinyin_ref = use_node_ref();
    let latest_query = use_mut_ref(String::new);
    {
        let latest_query = latest_query.clone();
        let query = (*pinyin_input).clone();
        use_effect_with(query, move |query| {
            *latest_query.borrow_mut() = query.clone();
            || ()
        });
    }
    {
        let pinyin_input = pinyin_input.clone();
        let pinyin_ref = pinyin_ref.clone();
        let latest_query = latest_query.clone();
        let can_type = session.game.as_ref().is_some_and(|game| !game.finished());
        let document = document.clone();
        use_effect_with(can_type, move |can_type| {
            let listener = if *can_type {
                Some(EventListener::new(&document, "keydown", move |raw| {
                    let event = raw.unchecked_ref::<KeyboardEvent>();
                    let Some(shortcut) = KeyboardShortcut::new(event) else {
                        return;
                    };
                    let Some(PinyinShortcut::Letter(letter)) = PinyinShortcut::parse(&shortcut) else {
                        return;
                    };
                    shortcut.prevent_default();
                    let next_query = {
                        let mut query = latest_query.borrow_mut();
                        query.push(letter);
                        query.clone()
                    };
                    pinyin_input.set(next_query);
                    let pinyin_ref = pinyin_ref.clone();
                    Timeout::new(0, move || {
                        if let Some(input) = pinyin_ref.cast::<HtmlInputElement>() {
                            let _ = input.focus();
                        }
                    })
                    .forget();
                }))
            } else {
                None
            };
            move || drop(listener)
        });
    }
    let on_pinyin_input = {
        let pinyin_input = pinyin_input.clone();
        let latest_query = latest_query.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            let value = input.value();
            *latest_query.borrow_mut() = value.clone();
            pinyin_input.set(value);
        })
    };
    let on_pinyin_key = {
        let session = session.clone();
        let pinyin_input = pinyin_input.clone();
        let latest_query = latest_query.clone();
        Callback::from(move |event: KeyboardEvent| {
            let Some(game) = session.game.as_ref() else {
                return;
            };
            let (base, typed_tone) = zipeek_exercises::crossword::normalize_pinyin(&pinyin_input);
            let explicit_tone = pinyin_input
                .chars()
                .last()
                .is_some_and(|ch| ('1'..='5').contains(&ch));
            if event.key() == "Escape" {
                event.prevent_default();
                *latest_query.borrow_mut() = String::new();
                pinyin_input.set(String::new());
                return;
            }
            if base.is_empty() {
                return;
            }
            let matches: Vec<_> = game
                .pinyin_tiles()
                .into_iter()
                .filter(|tile| tile.syllable == base)
                .collect();
            let requested_tone = if event.key().len() == 1 {
                event
                    .key()
                    .parse::<u8>()
                    .ok()
                    .filter(|tone| (1..=5).contains(tone))
            } else {
                None
            };
            if event.key() != "Enter" && requested_tone.is_none() {
                return;
            }
            let candidates: Vec<_> = matches
                .into_iter()
                .filter(|tile| {
                    requested_tone
                        .or(explicit_tone.then_some(typed_tone))
                        .is_none_or(|tone| tile.tone == tone)
                })
                .collect();
            let distinct: BTreeSet<_> = candidates
                .iter()
                .map(|tile| (tile.character, tile.tone))
                .collect();
            if distinct.len() == 1 {
                event.prevent_default();
                if let Some(tile) = candidates.first() {
                    session.dispatch(CrosswordAction::SelectTile(tile.bank_index));
                    *latest_query.borrow_mut() = String::new();
                    pinyin_input.set(String::new());
                }
            } else if requested_tone.is_some() && !candidates.is_empty() {
                event.prevent_default();
            }
        })
    };
    let pinyin_matches = session
        .game
        .as_ref()
        .map(|game| {
            let (base, _) = zipeek_exercises::crossword::normalize_pinyin(&pinyin_input);
            let mut found = game
                .pinyin_tiles()
                .into_iter()
                .filter(|tile| !base.is_empty() && tile.syllable.starts_with(&base))
                .collect::<Vec<_>>();
            found.sort_by_key(|tile| (tile.syllable.clone(), tile.tone, tile.character));
            found.dedup_by_key(|tile| (tile.syllable.clone(), tile.tone, tile.character));
            found
        })
        .unwrap_or_default();

    PinyinController {
        query: pinyin_input,
        input_ref: pinyin_ref,
        on_input: on_pinyin_input,
        on_key: on_pinyin_key,
        matches: pinyin_matches,
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct PinyinPopoverProps {
    pub query: String,
    pub input_ref: NodeRef,
    pub on_input: Callback<InputEvent>,
    pub on_key: Callback<KeyboardEvent>,
    pub on_select: Callback<usize>,
    pub on_close: Callback<()>,
    pub matches: Vec<PinyinTile>,
}

#[function_component(PinyinPopover)]
pub(super) fn pinyin_popover(props: &PinyinPopoverProps) -> Html {
    if props.query.is_empty() {
        return Html::default();
    }
    let on_close = {
        let close = props.on_close.clone();
        Callback::from(move |_| close.emit(()))
    };
    html! {
        <aside
            class="crossword-pinyin-popover fixed bottom-28 left-1/2 z-50 w-[min(26rem,calc(100vw-1.5rem))] -translate-x-1/2 rounded-2xl border border-line bg-raised p-3 shadow-2xl"
            role="group"
            aria-label="Pinyin character suggestions"
        >
            <div
                class="flex items-center gap-2"
            >
                <Icon
                    data={IconData::LUCIDE_SEARCH}
                    width="18"
                    height="18"
                />
                <input
                    id="crossword-pinyin"
                    ref={props.input_ref.clone()}
                    type="text"
                    autocomplete="off"
                    spellcheck="false"
                    aria-label="Type Pinyin"
                    value={props.query.clone()}
                    oninput={props.on_input.clone()}
                    onkeydown={props.on_key.clone()}
                    class="min-w-0 flex-1 bg-transparent text-base text-ink outline-none"
                />
                <button
                    type="button"
                    aria-label="Close Pinyin suggestions"
                    class="rounded-lg border border-line p-2 text-muted hover:text-ink"
                    onclick={on_close}
                >
                    <Icon
                        data={IconData::LUCIDE_X}
                        width="16"
                        height="16"
                    />
                </button>
            </div>
            <PinyinMatches
                matches={props.matches.clone()}
                on_select={props.on_select.clone()}
                on_close={props.on_close.clone()}
            />
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::PinyinShortcut;

    #[test]
    fn shortcuts_accept_only_single_ascii_letters() {
        assert!(matches!(PinyinShortcut::parse_key("a"), Some(PinyinShortcut::Letter('a'))));
        assert!(matches!(PinyinShortcut::parse_key("Z"), Some(PinyinShortcut::Letter('z'))));
        for key in ["", "Enter", "aa", "1", "ü", "é"] {
            assert!(PinyinShortcut::parse_key(key).is_none(), "{key}");
        }
    }
}
