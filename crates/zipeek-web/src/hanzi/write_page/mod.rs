use web_sys::HtmlInputElement;

mod data;
mod pagination;
mod ranking;
mod result_row;
mod results;
mod route_query;
mod search;
mod source_controls;
mod state;
mod word_set_picker;
mod workspace;

use crate::shared::ui::InlineError;
use crate::word_sets::WordSetId;
use yew::prelude::*;
use zipeek_core::Word;

use results::{VocabularyResults, visible_words};
use source_controls::VocabularySourceControls;
use state::WriteHanziAction;
use workspace::WritingWorkspace;

#[derive(Properties, PartialEq)]
struct WriteHanziRouteStatusProps {
    message: String,
}

#[function_component(WriteHanziRouteStatus)]
fn write_hanzi_route_status(props: &WriteHanziRouteStatusProps) -> Html {
    if props.message.is_empty() {
        return Html::default();
    }
    html! {
        <p
            role="status"
            data-component="write-hanzi-route-status"
            data-write-hanzi-deeplink-status=""
            class="text-xs text-muted"
        >
            {props.message.clone()}
        </p>
    }
}

#[function_component(WriteHanziPage)]
pub fn write_hanzi_page() -> Html {
    let (state, available_sets) = data::use_write_hanzi_data();

    let choose_word = {
        let state = state.clone();
        Callback::from(move |word: Word| state.dispatch(WriteHanziAction::ChooseWord(word)))
    };
    let switch_mode = {
        let state = state.clone();
        Callback::from(move |next: state::VocabularyMode| {
            state.dispatch(WriteHanziAction::SwitchMode(next))
        })
    };
    let on_set_change = {
        let state = state.clone();
        Callback::from(move |id: WordSetId| state.dispatch(WriteHanziAction::SelectSet(id)))
    };
    let on_query_input = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(WriteHanziAction::QueryChanged(input.value()));
        })
    };

    let on_search_keydown = {
        let state = state.clone();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowDown" => {
                event.prevent_default();
                state.dispatch(WriteHanziAction::MoveHighlight(1));
            }
            "ArrowUp" => {
                event.prevent_default();
                state.dispatch(WriteHanziAction::MoveHighlight(-1));
            }
            "Escape" => state.dispatch(WriteHanziAction::CloseSuggestions),
            "Enter" => {
                if !state.suggestions_open {
                    return;
                }
                let matches = visible_words(&state.results, state.mode, &state.query);
                if let Some(word) = matches.get(
                    state
                        .page
                        .saturating_mul(state::PAGE_SIZE)
                        .saturating_add(state.highlighted),
                ) {
                    event.prevent_default();
                    state.dispatch(WriteHanziAction::ChooseWord(word.clone()));
                }
            }
            _ => {}
        })
    };
    let on_search_focus = {
        let state = state.clone();
        Callback::from(move |_: FocusEvent| state.dispatch(WriteHanziAction::OpenSuggestions))
    };
    let on_page = {
        let state = state.clone();
        Callback::from(move |page: usize| state.dispatch(WriteHanziAction::GoToPage(page)))
    };
    let on_open_suggestions = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(WriteHanziAction::OpenSuggestions))
    };
    let on_character = {
        let state = state.clone();
        Callback::from(move |index| state.dispatch(WriteHanziAction::SelectCharacter(index)))
    };

    let active_word_id = if state.chosen.is_none() && state.suggestions_open {
        visible_words(&state.results, state.mode, &state.query)
            .get(
                state
                    .page
                    .saturating_mul(state::PAGE_SIZE)
                    .saturating_add(state.highlighted),
            )
            .map(|word| word.id.as_i32())
    } else {
        None
    };

    let direct_word_status = html! {
        <>
            <WriteHanziRouteStatus message={state.direct_status.clone()} />
            if let Some(error) = &state.direct_error {
                <InlineError message="Could not load selected word" code="DICTIONARY_WORD" details={error.clone()} />
            }
        </>
    };
    html! {
        <main
            data-component="write-hanzi-page"
            data-state={if state.results.is_none() { "loading" } else if state.chosen.is_some() { "selected" } else { "searching" }}
            class="mx-auto flex w-full max-w-7xl flex-col gap-3 p-2 sm:p-3 writing-desktop:h-full writing-desktop:min-h-0 writing-desktop:overflow-hidden writing-desktop:!p-0"
        >
            <div
                class="grid min-h-0 items-start gap-3 lg:grid-cols-[minmax(340px,390px)_minmax(0,1fr)] writing-desktop:h-full writing-desktop:flex-1 writing-desktop:items-stretch"
            >
                <section
                    class="min-h-0 min-w-0 rounded-2xl border border-line bg-surface p-3 space-y-3 writing-desktop:flex writing-desktop:flex-col writing-desktop:overflow-hidden"
                    aria-label="Choose vocabulary for writing"
                    data-component="write-hanzi-vocabulary-source"
                >
                    <h2 class="text-base font-semibold">{"Words"}</h2>
                    {direct_word_status}
                    <VocabularySourceControls
                        mode={state.mode}
                        selected_set={state.selected_set.clone()}
                        query={state.query.clone()}
                        submitted={state.submitted.clone()}
                        loading={state.results.is_none()}
                        available_sets={available_sets.clone()}
                        on_switch_mode={switch_mode}
                        on_set_change={on_set_change}
                        on_query_input={on_query_input}
                        on_keydown={on_search_keydown}
                        on_focus={on_search_focus}
                        expanded={state.suggestions_open}
                        {active_word_id}
                    />
                    <VocabularyResults
                        results={state.results.clone()}
                        mode={state.mode}
                        submitted={state.submitted.clone()}
                        query={state.query.clone()}
                        selected={state.chosen.clone()}
                        expanded={state.suggestions_open && (state.mode == state::VocabularyMode::Search || available_sets.as_ref().is_some_and(|sets| !sets.is_empty()))}
                        highlighted={state.highlighted}
                        page={state.page}
                        on_page={on_page}
                        on_select={choose_word}
                        on_open={on_open_suggestions}
                        on_retry={Callback::from({ let state = state.clone(); move |_: MouseEvent| state.dispatch(WriteHanziAction::RetrySearch) })}
                    />
                </section>
                <WritingWorkspace
                    word={state.chosen.clone()}
                    character_index={state.character_index}
                    on_character={on_character}
                />
            </div>
        </main>
    }
}
