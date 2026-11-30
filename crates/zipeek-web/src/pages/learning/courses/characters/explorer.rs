use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::state::CharactersState;
use crate::services::database::CHARACTER_PAGE_SIZE;

#[derive(Properties, PartialEq)]
pub(super) struct ExplorerProps {
    pub state: CharactersState,
    pub on_page: Callback<usize>,
}

#[function_component(CharacterExplorer)]
pub(super) fn character_explorer(props: &ExplorerProps) -> Html {
    let state = &props.state;
    let data = state.current_page();
    let total_pages = data.map_or(1, |page| page.count.div_ceil(CHARACTER_PAGE_SIZE).max(1));
    let previous = {
        let on_page = props.on_page.clone();
        let page = state.page;
        Callback::from(move |_: MouseEvent| on_page.emit(page.saturating_sub(1)))
    };
    let next = {
        let on_page = props.on_page.clone();
        let page = state.page;
        Callback::from(move |_: MouseEvent| on_page.emit(page + 1))
    };
    html! {
        <section data-character-explorer="" class="min-w-0 overflow-hidden rounded-2xl border border-line bg-surface p-3 shadow-lg lg:h-[166px]">
            <div class="flex items-center justify-between gap-2">
                <h2 class="text-sm font-bold text-ink">{"Character Explorer"}</h2>
                <div class="flex items-center gap-2">
                    <span class="text-xs tabular-nums text-muted">{format!("{}/{}", state.page + 1, total_pages)}</span>
                    <button type="button" aria-label="Previous character page" disabled={state.page == 0} onclick={previous} class="rounded-lg border border-line px-2 py-1 text-sm text-ink disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="16px" height="16px" />
                    </button>
                    <button type="button" aria-label="Next character page" disabled={data.is_none() || state.page + 1 >= total_pages} onclick={next} class="rounded-lg border border-line px-2 py-1 text-sm text-ink disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px" height="16px" />
                    </button>
                </div>
            </div>
            if let Some(message) = state.error() {
                <p role="alert" class="mt-3 text-sm text-red-500">{message}</p>
            } else if let Some(page) = data {
                <div class="mt-3 flex h-[105px] flex-wrap content-start gap-1 overflow-y-auto" aria-label="Characters in selected collection">
                    {for page.characters.iter().map(|item| html! {
                        <span key={item.character.clone()} title={format!("{} / U+{:X}", item.pinyin.as_deref().unwrap_or("Reading unavailable"), item.unicode_scalar)} class="rounded-md border border-line bg-raised px-2 py-1 text-lg text-ink">{&item.character}</span>
                    })}
                </div>
            } else {
                <p class="mt-3 text-sm text-muted">{"Loading characters..."}</p>
            }
        </section>
    }
}
