pub use word_card::BrowseWordRelations;
use zipeek_ui::typography::Typography;
mod fade;
mod pagination;
mod status;
use fade::BrowseFade;
mod word_card;

use crate::app::*;
use crate::dictionary::hooks::use_browse;
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use crate::word_sets::use_word_sets;
use yew::prelude::*;

use crate::dictionary::state::PAGE_SIZE;
use crate::dictionary::state::SearchMode;
use crate::dictionary::state::SearchState;
use zipeek_core::WordId;

use self::{pagination::BrowsePagination, status::*, word_card::BrowseWordCard};

#[function_component(BrowseResults)]
pub fn browse_results() -> Html {
    let state = use_browse();
    let preferences = use_preferences_store();
    let profile = preferences.read().presentation.lexical_browse(browse_presentation_defaults(), browse_presentation_layout());
    let sets = use_word_sets();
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
        Callback::from(move |_| state.retry())
    };
    let on_toggle = {
        let sets = sets.clone();
        Callback::from(move |(id, included): (WordId, bool)| {
            if let Some(set) = sets.selected_set() {
                sets.set_membership(set.id.clone(), id, included);
            }
        })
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
        || (matches!(&state.snapshot().status, SearchState::Ready)
            && state.snapshot().blocked.is_none()
            && state.snapshot().request.saved_word_ids.is_none()
            && state.snapshot().request.word_set.is_none()
            && state.snapshot().search_request(SearchMode::CurrentPage)
                != state.snapshot().request);
    let status_component = match &state.snapshot().status {
        SearchState::Loading if state.snapshot().visible_words.is_empty() => html! {
            <p
                class="flex min-h-40 items-center justify-center text-sm text-muted"
                role="status"
            >
                {"Loading dictionary results…"}
            </p>
        },
        SearchState::Failed(_) if state.snapshot().visible_words.is_empty() => Html::default(),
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
                                set.word_ids.binary_search(&word.word.id.as_i32()).is_ok()
                            });
                            html! {
                                <BrowseWordCard
                                    key={word.word.id.as_i32().to_string()}
                                    word={word.clone()}
                                    profile={profile.clone()}
                                    included={included}
                                    on_toggle={on_toggle.clone()}
                                    busy={sets.busy()}
                                />
                            }
                        })}
                    </ul>

                </div>
            }
        }
    };

    let failure = match &state.snapshot().status {
        SearchState::Failed(failure) => Some(failure.clone()),
        _ => None,
    };
    let show_viewport = failure.is_none() || !state.snapshot().visible_words.is_empty();
    let show_pagination = failure.is_none() && state.snapshot().total > 0;

    html! {
        <section
            data-component="browse-results"
            class="flex flex-col gap-3"
            aria-busy={pending.to_string()}
            data-browse-loading={pending.then_some("")}
        >
            if let Some(failure) = failure {
                <div class="rounded-xl border border-line bg-surface">
                    <BrowseError
                        {failure}
                        on_retry={retry}
                    />
                </div>
                if show_viewport {
                    <p
                        class={Typography::BodyMuted.class()}
                        role="status"
                    >
                        {"Showing previous results. The latest search failed."}
                    </p>
                }
            }
            if show_viewport {
                <div class="relative rounded-xl border border-line bg-surface">
                    <div>
                        <BrowseFade generation={state.snapshot().visible_generation.map_or(0, |value| value.wrapping_add(1))}>
                            {status_component}
                        </BrowseFade>
                    </div>
                    if pending {
                        <BrowseLoading />
                    }
                </div>
            }
            if show_pagination {
                <BrowsePagination
                    offset={state.snapshot().visible_offset}
                    total={state.snapshot().total}
                    disabled={pending}
                    on_first={first}
                    on_last={last}
                    on_previous={previous}
                    on_next={next}
                />
            }
        </section>
    }
}
