mod relations;
pub use relations::BrowseWordRelations;

use crate::app::Route;
use crate::dictionary::{DictionaryEntrySummary, PartOfSpeechBadges};
use crate::speech::ListenButton;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;
use zipeek_core::WordId;

#[derive(Properties, PartialEq)]
pub struct BrowseWordCardProps {
    pub word: DictionaryEntrySummary,
    pub included: Option<bool>,
    pub on_toggle: Callback<(WordId, bool)>,
    pub busy: bool,
}

#[function_component(BrowseWordCard)]
pub fn browse_word_card(props: &BrowseWordCardProps) -> Html {
    let word = &props.word.word;
    let id = word.id.as_i32();
    let kind = props.word.kind.replace('_', " ");
    let subtype = props
        .word
        .expression_subtype
        .as_deref()
        .map(|value| match value {
            "chengyu" => "成语",
            "yanyu" => "谚语",
            "xiehouyu" => "歇后语",
            "guanyongyu" => "惯用语",
            "suyu" => "俗语",
            other => other,
        });
    let traditional = word
        .traditional
        .as_ref()
        .filter(|traditional| *traditional != &word.simplified)
        .map(|traditional| {
            html! {
                <span
                    class="text-xs leading-tight text-muted" title="Traditional Chinese"
                    lang="zh-Hant"
                >
                    {traditional}
                </span>
            }
        })
        .unwrap_or_default();
    let toggle_button = if let Some(included) = props.included {
        let on_toggle = props.on_toggle.clone();
        let word_id = word.id;
        let on_toggle_saved_word = Callback::from(move |_| on_toggle.emit((word_id, !included)));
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
                class="grid size-10 shrink-0 place-items-center rounded-lg text-accent hover:text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                disabled={props.busy}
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
                classes="grid size-10 shrink-0 place-items-center rounded-lg text-muted hover:text-accent focus-visible:outline-2 focus-visible:outline-accent"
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
            class="flex min-h-16 min-w-0 items-center gap-2 border-b border-line px-3 py-2 transition-colors duration-150 last:border-b-0 hover:bg-raised/60 motion-reduce:transition-none"
            data-browse-word-id={id.to_string()}
            data-entry-kind={props.word.kind.clone()}
            data-expression-subtype={props.word.expression_subtype.clone().unwrap_or_default()}
        >
            <Link<Route> to={Route::BrowseEntry { id }} classes="browse-entry-link flex min-w-0 flex-1 flex-col gap-1" >
                <div
                    class="flex min-w-0 flex-col justify-center gap-1"
                >
                    <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                    <span
                        class="break-words text-lg font-semibold leading-snug"
                        data-browse-headword=""
                        lang="zh-Hans"
                    >
                        {&word.simplified}
                    </span>
                    {traditional}
                    </div>
                    <span
                        class="break-words text-xs text-muted"
                    >
                        {&word.pinyin}
                    </span>
                </div>
                <div
                    class="min-w-0"
                >
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="text-xs capitalize text-muted">{kind}</span>
                        if let Some(subtype) = subtype {
                            <span class="text-xs text-muted">{subtype}</span>
                        }
                        <PartOfSpeechBadges codes={word.part_of_speech.iter().map(ToString::to_string).collect::<Vec<_>>()} />
                    </div>
                </div>
            </Link<Route>>
            <div class="flex shrink-0 items-center gap-1">
                <ListenButton hanzi={word.simplified.clone()} pinyin={Some(AttrValue::from(word.pinyin_numeric.clone().unwrap_or_else(|| word.pinyin.clone())))} compact={true} />
                {toggle_button}
                <Link<Route> to={Route::BrowseEntry { id }} classes="grid size-8 place-items-center text-muted" >
                    <span data-browse-open-entry="" class="sr-only">{"Open entry"}</span><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
                </Link<Route>>
            </div>
        </li>
    }
}
