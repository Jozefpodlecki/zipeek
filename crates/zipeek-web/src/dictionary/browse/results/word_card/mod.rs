pub mod meaning_panel;
pub mod relations;

use crate::speech::components::listen_button::ListenButton;
use crate::app::routing::Route;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_core::Word;

#[derive(Properties, PartialEq)]
pub(super) struct BrowseWordCardProps {
    pub word: Word,
    pub included: Option<bool>,
    pub on_toggle: Callback<i32>,
}

#[function_component(BrowseWordCard)]
pub(super) fn browse_word_card(props: &BrowseWordCardProps) -> Html {
    let id = props.word.id.as_i32();
    let definitions = props
        .word
        .english
        .as_deref()
        .unwrap_or("Meaning unavailable")
        .split('|')
        .map(str::trim)
        .filter(|definition| !definition.is_empty())
        .collect::<Vec<_>>();
    let displayed_meanings = if definitions.is_empty() {
        "Meaning unavailable".to_owned()
    } else {
        definitions
            .iter()
            .take(2)
            .copied()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let traditional = props
        .word
        .traditional
        .as_ref()
        .filter(|traditional| *traditional != &props.word.simplified)
        .map(|traditional| {
            html! {
                <span
                    class="truncate text-[0.7rem] leading-tight text-muted"
                    lang="zh-Hant"
                >
                    {traditional}
                </span>
            }
        })
        .unwrap_or_default();
    let toggle_button = if let Some(included) = props.included {
        let on_toggle = props.on_toggle.clone();
        let on_toggle_saved_word = Callback::from(move |_| on_toggle.emit(id));
        let label = if included {
            "Remove from Word Set"
        } else {
            "Add to Word Set"
        };
        html! {
            <button
                type="button"
                data-toggle-saved-word=""
                aria-label={label}
                title={label}
                aria-pressed={included.to_string()}
                class="grid size-10 shrink-0 place-items-center rounded-lg border border-line text-accent hover:border-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                onclick={on_toggle_saved_word}
            >
                <Icon
                    data={if included { IconData::LUCIDE_BOOKMARK_MINUS } else { IconData::LUCIDE_BOOKMARK_PLUS }}
                    width="18px"
                    height="18px"
                />
            </button>
        }
    } else {
        html! {
            <span data-choose-word-set="" title="Choose a Word Set to save this word">
            <Link<Route>
                to={Route::Profile}
                classes="grid size-10 shrink-0 place-items-center rounded-lg border border-line text-muted hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-accent"
            >
                <span class="sr-only">{"Choose a Word Set to save this word"}</span>
                <Icon data={IconData::LUCIDE_BOOKMARK_PLUS} width="18px" height="18px" />
            </Link<Route>>
            </span>
        }
    };

    html! {
        <li
            data-component="browse-result"
            class="flex h-16 min-w-0 items-center gap-2 border-b border-line px-3 py-1 transition-colors duration-150 last:border-b-0 hover:bg-raised/60 motion-reduce:transition-none"
            data-browse-word-id={id.to_string()}
        >
            <Link<Route> to={Route::BrowseEntry { id }} classes="browse-entry-link grid h-full min-w-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-center gap-2 sm:grid-cols-[minmax(0,14rem)_minmax(0,1fr)]" >
                <div
                    class="flex min-w-0 flex-col justify-center gap-0"
                >
                    <span
                        class="truncate text-xl font-semibold leading-none"
                        data-browse-headword=""
                        lang="zh-Hans"
                    >
                        {&props.word.simplified}
                    </span>
                    <span
                        class="truncate text-xs text-muted"
                    >
                        {&props.word.pinyin}
                    </span>
                    {traditional}
                </div>
                <div
                    class="min-w-0"
                >
                    <p
                        id={format!("browse-meanings-{id}")}
                        class="line-clamp-2 text-sm leading-snug"
                    >
                        {displayed_meanings}
                    </p>
                </div>
            </Link<Route>>
            <div class="flex shrink-0 items-center gap-1">
                <ListenButton hanzi={props.word.simplified.clone()} pinyin={Some(AttrValue::from(props.word.pinyin_numeric.clone().unwrap_or_else(|| props.word.pinyin.clone())))} compact={true} />
                {toggle_button}
                <Link<Route> to={Route::BrowseEntry { id }} classes="grid size-8 place-items-center text-muted" >
                    <span data-browse-open-entry="" class="sr-only">{"Open entry"}</span><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
                </Link<Route>>
            </div>
        </li>
    }
}
