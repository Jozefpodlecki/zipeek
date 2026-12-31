use yew::prelude::*;
use yew_icons::IconData;
use zipeek_db::word_sets::*;
use zipeek_ui::{attributes::DataAttributes, button::IconButton};

use super::{query_editor::QueryEditor, state::VocabularyMode, word_set_picker::WordSetPicker};

#[derive(Properties, PartialEq)]
pub struct VocabularySourceControlsProps {
    pub(super) mode: VocabularyMode,
    pub(super) selected_set: Option<WordSetId>,
    pub(super) query: String,
    pub(super) submitted: String,
    pub(super) loading: bool,
    pub(super) available_sets: Option<Vec<UserWordSet>>,
    pub(super) on_switch_mode: Callback<VocabularyMode>,
    pub(super) on_set_change: Callback<WordSetId>,
    pub(super) on_query_input: Callback<String>,
    pub(super) on_keydown: Callback<KeyboardEvent>,
    pub(super) on_focus: Callback<FocusEvent>,
    pub on_refresh: Callback<MouseEvent>,
    pub(super) active_word_id: Option<i32>,
}

#[function_component(VocabularySourceControls)]
pub fn vocabulary_source_controls(props: &VocabularySourceControlsProps) -> Html {
    let available_sets = props.available_sets.as_deref();
    let has_sets = available_sets.is_some_and(|items| !items.is_empty());
    let on_set_change = props.on_set_change.clone();
    let vocabulary_mode_content = {
        if props.mode == VocabularyMode::Sets {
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
    html! {
        <>
            <div
                class="grid grid-cols-2 gap-2"
                role="group"
                aria-label="Vocabulary source"
            >
                {for [
                    (VocabularyMode::Sets, "My sets", IconData::LUCIDE_BOOKMARK),
                    (VocabularyMode::Search, "Search", IconData::LUCIDE_SEARCH),
                ].into_iter().map(|(value, label, icon)| {
                    let switch_mode = props.on_switch_mode.clone();
                    let on_switch_mode = Callback::from(move |_| switch_mode.emit(value));
                    let active = props.mode == value;
                    let button_classes = classes!(
                        "inline-flex", "min-h-11", "items-center", "justify-center",
                        "rounded-lg", "border", "px-3", "py-2", "text-sm", "font-semibold",
                        "disabled:opacity-40",
                        if active { "border-accent bg-brand-action text-white" }
                        else { "border-line bg-raised text-muted" },
                    );
                    html! {
                        <IconButton
                            key={value.as_str()}
                            disabled={value == VocabularyMode::Sets && !has_sets}
                            pressed={active.to_string()}
                            class={button_classes}
                            on_click={on_switch_mode}
                            label={label}
                            title={label}
                            icon={icon}
                            width="20px"
                            height="20px"
                            data={DataAttributes::default().with("data-vocabulary-source", value.as_str())}
                        />
                    }
                })}
            </div>
            {vocabulary_mode_content}
            if props.mode == VocabularyMode::Search || has_sets {
                <QueryEditor
                    query={props.query.clone()}
                    structured={props.mode == VocabularyMode::Search}
                    loading={props.loading || (props.mode == VocabularyMode::Search && props.query.trim() != props.submitted.trim())}
                    active_word_id={props.active_word_id}
                    on_change={props.on_query_input.clone()}
                    on_keydown={props.on_keydown.clone()}
                    on_focus={props.on_focus.clone()}
                    on_refresh={props.on_refresh.clone()}
                />
            }
        </>
    }
}
