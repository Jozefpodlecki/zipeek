use crate::shared::ui::SearchActions;
use web_sys::HtmlInputElement;
use super::{state, word_set_picker::WordSetPicker};
use crate::word_sets::{UserWordSet, WordSetId};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct VocabularySourceControlsProps {
    pub(super) mode: state::VocabularyMode,
    pub(super) selected_set: Option<WordSetId>,
    pub(super) query: String,
    pub(super) submitted: String,
    pub(super) loading: bool,
    pub(super) available_sets: Option<Vec<UserWordSet>>,
    pub(super) on_switch_mode: Callback<state::VocabularyMode>,
    pub(super) on_set_change: Callback<WordSetId>,
    pub(super) on_query_input: Callback<String>,
    pub(super) on_keydown: Callback<KeyboardEvent>,
    pub(super) on_focus: Callback<FocusEvent>,
    pub(super) expanded: bool,
    pub(super) active_word_id: Option<i32>,
}

#[function_component(VocabularySourceControls)]
pub fn vocabulary_source_controls(props: &VocabularySourceControlsProps) -> Html {
    let available_sets = props.available_sets.as_deref();
    let has_sets = available_sets.is_some_and(|items| !items.is_empty());
    let on_set_change = props.on_set_change.clone();
    let input = use_node_ref();
    let change = props.on_query_input.clone();
    let on_query_input = change.reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    let vocabulary_mode_content = {
        if props.mode == state::VocabularyMode::Sets {
            match available_sets {
                None => html! {
                <p
                    role="alert"
                    class="text-sm text-danger"
                >
                    {"Saved Word Sets could not be read."}
                </p>},
                Some(items) if items.is_empty() => Html::default(),
                Some(items) => html! {
                    <div
                        class="space-y-2"
                    >
                        <WordSetPicker
                            sets={items.to_vec()}
                            selected={props.selected_set.clone().or_else(|| items.first().map(|set| set.id.clone()))}
                            on_select={on_set_change.clone()}
                        />
                    </div>
                },
            }
        } else {
            Html::default()
        }
    };
    let search_progress_indicator = if props.loading
        || (props.mode == state::VocabularyMode::Search
            && props.query.trim() != props.submitted.trim())
    {
        html! {<span role="status" aria-label="Loading vocabulary" class="h-4 w-4 shrink-0 animate-spin rounded-full border-2 border-accent border-t-transparent" />}
    } else {
        Html::default()
    };
    html! {
        <>
                    <div
                        class="grid grid-cols-2 gap-2"
                        role="group"
                        aria-label="Vocabulary source"
                    >
                        {for [(state::VocabularyMode::Sets, "My sets"), (state::VocabularyMode::Search, "Search")].into_iter().map(|(value, label)| {
                            let switch_mode = props.on_switch_mode.clone();
                            let on_switch_mode = Callback::from(move |_| switch_mode.emit(value));
                            let element_classes_1 = classes!(
                                            "rounded-lg",
                                            "border",
                                            "px-3",
                                            "py-2",
                                            "text-sm",
                                            "font-semibold",
                                            "disabled:opacity-40",
                                            if props.mode == value { "border-accent" } else { "border-line" },
                                            if props.mode == value { "bg-brand-action" } else { "bg-raised" },
                                            if props.mode == value { "text-white" } else { "text-muted" },
                                        );
                            html! {
                                <button
                                    key={value.as_str()}
                                    type="button"
                                    data-vocabulary-source={value.as_str()}
                                    disabled={value == state::VocabularyMode::Sets && !has_sets}
                                    aria-pressed={(props.mode == value).to_string()}
                                    class={element_classes_1}
                                    onclick={on_switch_mode}
                                >
                                    {label}
                                </button>
                            }
                        })}
                    </div>
            {vocabulary_mode_content}
            if props.mode == state::VocabularyMode::Search || has_sets {
            <div class="space-y-2">
                <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-2 focus-within:border-accent/60">
                    <input
                        ref={input.clone()}
                        id="write-hanzi-search"
                        type="text"
                        aria-label="Find a Chinese word"
                        maxlength="128"
                        role="combobox"
                        aria-autocomplete="list"
                        aria-controls="write-hanzi-suggestions"
                        aria-expanded={props.expanded.to_string()}
                        aria-activedescendant={if props.expanded && !props.loading {props.active_word_id.map(|id| format!("write-hanzi-suggestion-{id}"))} else {None}}
                        autocomplete="off"
                        placeholder={if props.mode == state::VocabularyMode::Sets {"Find in this set"} else {"Find English, Hanzi or pinyin"}}
                        class="min-w-0 flex-1 border-0 bg-transparent px-2 py-2 text-sm outline-none shadow-none focus:outline-none focus:ring-0 focus:shadow-none write-hanzi-combobox"
                        value={props.query.clone()}
                        oninput={on_query_input}
                        onkeydown={props.on_keydown.clone()}
                        onfocus={props.on_focus.clone()}
                    />
                    {search_progress_indicator}
                    <SearchActions value={props.query.clone()} input={input} on_change={props.on_query_input.clone()} />
                </div>
            </div>
            }
        </>
    }
}
