use crate::word_sets::{MIN_PRACTICE_WORDS, UserWordSet};
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use zipeek_exercises::practice_draft::VocabularySource;

#[derive(Properties, PartialEq)]
pub struct PersonalWordSetSelectorProps {
    pub selected_reference: String,
    pub personal_sets: Vec<UserWordSet>,
    pub on_change: Callback<VocabularySource>,
}

#[function_component(PersonalWordSetSelector)]
pub fn personal_word_set_selector(props: &PersonalWordSetSelectorProps) -> Html {
    let on_saved = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: Event| {
            on_change.emit(VocabularySource::PersonalSet {
                reference: event.target_unchecked_into::<HtmlSelectElement>().value(),
            });
        })
    };

    html! {
        <label class="flex flex-col gap-2 text-sm font-semibold" data-component="practice-personal-word-set-selector">
            {"Selected Word Set"}
            <select
                data-vocabulary-set=""
                data-action="select-personal-word-set"
                value={props.selected_reference.clone()}
                onchange={on_saved}
                class="min-h-11 rounded-lg border border-line bg-raised px-3"
            >
                {for props.personal_sets.iter().map(|set| html! {
                    <option
                        key={set.id.to_string()}
                        value={set.id.to_string()}
                        disabled={set.word_ids.len() < MIN_PRACTICE_WORDS}
                    >
                        {format!("{} ({} words{})", set.name, set.word_ids.len(),
                            if set.word_ids.len() < MIN_PRACTICE_WORDS { " - needs 10" } else { "" })}
                    </option>
                })}
            </select>
            <span class="text-xs font-normal text-muted">
                {format!("This set is the entire vocabulary source. HSK filters do not apply. Practice requires at least {} distinct saved words.", MIN_PRACTICE_WORDS)}
            </span>
        </label>
    }
}
