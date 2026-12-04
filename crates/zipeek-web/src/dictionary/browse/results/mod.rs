mod fade;
mod pagination;
mod status;
use fade::BrowseFade;
mod word_card;
pub(super) use word_card::meaning_panel::BrowseMeaningPanel;
pub(super) use word_card::relations::BrowseWordRelations;

use crate::dictionary::hooks::use_browse;
use crate::word_sets::use_word_sets;
use web_sys::HtmlElement;
use yew::prelude::*;

use crate::dictionary::state::PAGE_SIZE;
use crate::dictionary::state::SearchMode;
use crate::dictionary::state::SearchState;
use crate::word_sets::WordSetsCommand;

use self::{
    pagination::BrowsePagination,
    status::{BrowseEmpty, BrowseError, BrowseLoading},
    word_card::BrowseWordCard,
};

#[function_component(BrowseResults)]
pub fn browse_results() -> Html {
    let state = use_browse();
    let sets = use_word_sets();
    let viewport = use_node_ref();
    {
        let viewport = viewport.clone();
        let scroll_top = state.snapshot().scroll_top;
        use_effect_with(state.snapshot().visible_generation, move |_| {
            if let Some(element) = viewport.cast::<HtmlElement>() {
                element.set_scroll_top(scroll_top);
            }
        });
    }
    let on_scroll = {
        let state = state.clone();
        Callback::from(move |event: Event| {
            let element = event.target_unchecked_into::<HtmlElement>();
            state.set_scroll_top(element.scroll_top());
        })
    };

    let previous = {
        let state = state.clone();
        Callback::from(move |_| state.previous_page())
    };
    let next = {
        let state = state.clone();
        Callback::from(move |_| state.next_page())
    };
    let retry = {
        let state = state.clone();
        Callback::from(move |_| state.submit_search(SearchMode::CurrentPage))
    };
    let on_toggle = {
        let sets = sets.clone();
        Callback::from(move |id: i32| sets.emit(WordSetsCommand::Toggle(id)))
    };
    let selected_set = sets.selected_set();

    let first = {
        let state = state.clone();
        Callback::from(move |_| state.first_page())
    };
    let last = {
        let state = state.clone();
        Callback::from(move |_| state.last_page())
    };
    let pending = matches!(&state.snapshot().status, SearchState::Loading)
        || (state.snapshot().blocked.is_none()
            && state.snapshot().request.saved_word_ids.is_none()
            && state.snapshot().request.word_set.is_none()
            && state.snapshot().search_request(SearchMode::CurrentPage)
                != state.snapshot().request);
    let status_component = match &state.snapshot().status {
        SearchState::Loading if state.snapshot().visible_generation.is_none() => Html::default(),
        SearchState::Failed(message) => html! {
            <BrowseError
                message={message.clone()}
                on_retry={retry}
                can_retry={state.snapshot().blocked.is_none()}
                show_regeneration_tip={state.snapshot().blocked.is_none()}
            />
        },
        _ if state.snapshot().visible_words.is_empty() => html! { <BrowseEmpty /> },
        _ => {
            let words = &state.snapshot().visible_words;
            html! {
                <div
                    data-browse-results=""
                    class="flex flex-col gap-3"
                >
                    <ul
                        data-component="browse-results-list"
                        aria-label="Dictionary search results"
                        class="overflow-hidden rounded-xl"
                    >
                        {for words.iter().take(PAGE_SIZE as usize).map(|word| {
                            let included = selected_set.map(|set| {
                                set.word_ids.binary_search(&word.id.as_i32()).is_ok()
                            });
                            html! {
                                <BrowseWordCard
                                    key={word.id.as_i32().to_string()}
                                    word={word.clone()}
                                    included={included}
                                    on_toggle={on_toggle.clone()}
                                />
                            }
                        })}
                    </ul>

                </div>
            }
        }
    };

    html! {
        <section
            data-component="browse-results"
            class="flex flex-col gap-3"
            aria-busy={pending.to_string()}
            data-browse-loading={pending.then_some("")}
        >
            <div class="relative h-[min(40rem,62dvh)] rounded-xl border border-line bg-surface">
                <div ref={viewport} onscroll={on_scroll} class="h-full overflow-y-auto">
                <BrowseFade generation={state.snapshot().visible_generation.map_or(0, |value| value.wrapping_add(1))}>
                    {status_component}
                </BrowseFade>
                </div>
                if pending { <BrowseLoading /> }
            </div>
            <BrowsePagination offset={state.snapshot().visible_offset} total={state.snapshot().total} disabled={pending || !matches!(&state.snapshot().status, SearchState::Ready)} on_first={first} on_last={last} on_previous={previous} on_next={next} />
        </section>
    }
}
