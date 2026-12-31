use yew::prelude::*;
use zipeek_core::Word;
use zipeek_db::word_sets::WordSetId;

use super::data::use_write_hanzi_data;
use super::results::*;
use super::source_controls::VocabularySourceControlsProps;
use super::state::*;

pub struct WritingVocabulary {
    state: UseReducerHandle<WriteHanziState>,
    source: VocabularySourceControlsProps,
    results: VocabularyResultsProps,
    on_character: Callback<usize>,
}

impl WritingVocabulary {
    pub fn chosen(&self) -> Option<&Word> {
        self.state.chosen.as_ref()
    }

    pub fn character_index(&self) -> usize {
        self.state.character_index
    }

    pub fn status(&self) -> &'static str {
        if self.state.results.is_none() {
            "loading"
        } else if self.state.chosen.is_some() {
            "selected"
        } else {
            "searching"
        }
    }

    pub fn direct(&self) -> &DirectWordState {
        &self.state.direct
    }

    pub fn picker_open(&self) -> bool {
        self.state.vocabulary_open()
    }

    pub fn toggle_picker(&self) -> Callback<MouseEvent> {
        let state = self.state.clone();
        Callback::from(move |_| state.dispatch(WriteHanziAction::ToggleVocabulary))
    }

    pub fn select_character(&self) -> Callback<usize> {
        self.on_character.clone()
    }

    pub fn into_picker(self) -> (VocabularySourceControlsProps, VocabularyResultsProps) {
        (self.source, self.results)
    }
}

#[hook]
pub fn use_writing_vocabulary() -> WritingVocabulary {
    let (state, available_sets) = use_write_hanzi_data();
    let choose_word = {
        let state = state.clone();
        Callback::from(move |word: Word| state.dispatch(WriteHanziAction::ChooseWord(word)))
    };
    let switch_mode = {
        let state = state.clone();
        Callback::from(move |next: VocabularyMode| {
            state.dispatch(WriteHanziAction::SwitchMode(next))
        })
    };
    let on_set_change = {
        let state = state.clone();
        Callback::from(move |id: WordSetId| state.dispatch(WriteHanziAction::SelectSet(id)))
    };
    let on_query_input = {
        let state = state.clone();
        Callback::from(move |value: String| {
            state.dispatch(WriteHanziAction::QueryChanged(value));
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
                if !state.suggestions_open || state.loading || state.query.trim() != state.submitted
                {
                    return;
                }
                let matches = visible_words(&state.results, state.mode, &state.query);
                if let Some(word) = matches.get(
                    state
                        .page
                        .saturating_mul(PAGE_SIZE)
                        .saturating_add(state.highlighted),
                ) {
                    event.prevent_default();
                    state.dispatch(WriteHanziAction::ChooseWord(word.clone()));
                } else if state.mode == VocabularyMode::Search {
                    event.prevent_default();
                    state.dispatch(WriteHanziAction::SubmitSearch(
                        state.query.trim().to_owned(),
                    ));
                    state.dispatch(WriteHanziAction::RetrySearch);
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

    let active_word_id = if state.suggestions_open {
        visible_words(&state.results, state.mode, &state.query)
            .get(
                state
                    .page
                    .saturating_mul(PAGE_SIZE)
                    .saturating_add(state.highlighted),
            )
            .map(|word| word.id.as_i32())
    } else {
        None
    };

    let retry_search = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(WriteHanziAction::RetrySearch))
    };
    let expanded = state.suggestions_open
        && (state.mode == VocabularyMode::Search
            || available_sets.as_ref().is_some_and(|sets| !sets.is_empty()));
    let refresh_search = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(WriteHanziAction::RefreshSearch))
    };
    let source = VocabularySourceControlsProps {
        mode: state.mode,
        selected_set: state.selected_set.clone(),
        query: state.query.clone(),
        submitted: state.submitted.clone(),
        loading: state.loading,
        available_sets,
        on_switch_mode: switch_mode,
        on_set_change,
        on_query_input,
        on_keydown: on_search_keydown,
        on_focus: on_search_focus,
        on_refresh: refresh_search,
        active_word_id,
    };
    let results = VocabularyResultsProps {
        results: state.results.clone(),
        mode: state.mode,
        submitted: state.submitted.clone(),
        query: state.query.clone(),
        selected: state.chosen.clone(),
        expanded,
        highlighted: state.highlighted,
        page: state.page,
        on_page,
        on_select: choose_word,
        on_open: on_open_suggestions,
        on_retry: retry_search,
        has_more: state.next_cursor.is_some(),
        loading: state.loading
            || (state.mode == VocabularyMode::Search && state.query.trim() != state.submitted),
        search_error: state.search_error.clone(),
        stale: state.mode == VocabularyMode::Search && state.query.trim() != state.results_query,
    };
    WritingVocabulary {
        state,
        source,
        results,
        on_character,
    }
}
