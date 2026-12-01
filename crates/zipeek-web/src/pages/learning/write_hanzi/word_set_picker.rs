use crate::services::word_sets::{UserWordSet, WordSetId};
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct WordSetPickerProps {
    pub sets: Vec<UserWordSet>,
    pub selected: Option<WordSetId>,
    pub on_select: Callback<WordSetId>,
}

fn matching_word_sets<'a>(sets: &'a [UserWordSet], query: &str) -> Vec<&'a UserWordSet> {
    let needle = query.trim().to_lowercase();
    sets.iter()
        .filter(|set| set.name.to_lowercase().contains(&needle))
        .take(40)
        .collect()
}

#[function_component(WordSetPicker)]
pub(super) fn word_set_picker(props: &WordSetPickerProps) -> Html {
    let query = use_state(String::new);
    let open = use_state(|| false);
    let highlighted = use_state(|| 0usize);
    let chosen = props.selected.as_ref().and_then(|id| props.sets.iter().find(|set| &set.id == id));
    let filtered = matching_word_sets(&props.sets, &query);
    let on_input = {
        let query = query.clone();
        let open = open.clone();
        let highlighted = highlighted.clone();
        Callback::from(move |event: InputEvent| {
            let element: HtmlInputElement = event.target_unchecked_into();
            query.set(element.value());
            highlighted.set(0);
            open.set(true);
        })
    };
    let on_focus = {
        let open = open.clone();
        Callback::from(move |_: FocusEvent| open.set(true))
    };
    let on_keydown = {
        let highlighted = highlighted.clone();
        let open = open.clone();
        let query = query.clone();
        let on_select = props.on_select.clone();
        let options: Vec<(WordSetId, String)> = filtered.iter().map(|set| (set.id.clone(), set.name.clone())).collect();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowDown" if !options.is_empty() => {
                event.prevent_default();
                highlighted.set((*highlighted + 1) % options.len());
                open.set(true);
            }
            "ArrowUp" if !options.is_empty() => {
                event.prevent_default();
                highlighted.set((*highlighted + options.len() - 1) % options.len());
                open.set(true);
            }
            "Enter" if *open => {
                if let Some((id, _)) = options.get(*highlighted) {
                    event.prevent_default();
                    on_select.emit(id.clone());
                    query.set(String::new());
                    open.set(false);
                }
            }
            "Escape" => open.set(false),
            _ => {}
        })
    };
    html! {
        <div class="relative" data-write-hanzi-set-picker="">
            <input
                type="text"
                role="combobox"
                aria-label="Choose word set"
                aria-autocomplete="list"
                aria-controls="write-hanzi-word-set-options"
                aria-expanded={open.to_string()}
                aria-activedescendant={if *open && !filtered.is_empty() { Some(format!("write-hanzi-set-option-{}", *highlighted)) } else { None }}
                autocomplete="off"
                placeholder={chosen.map(|set| set.name.clone()).unwrap_or_else(|| "Find a word set".to_owned())}
                value={(*query).clone()}
                class="w-full rounded-lg border border-line bg-raised px-3 py-3 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent"
                oninput={on_input}
                onfocus={on_focus}
                onkeydown={on_keydown}
            />
            if *open {
                <ul id="write-hanzi-word-set-options" role="listbox"
                    class="absolute z-30 mt-1 max-h-64 w-full overflow-y-auto rounded-xl border border-line bg-surface p-1 shadow-lg">
                    {for filtered.iter().enumerate().map(|(index, set)| {
                        let id = set.id.clone();
                        let choice_id = id.clone();
                        let on_select = props.on_select.clone();
                        let open = open.clone();
                        let query = query.clone();
                        let on_choose = Callback::from(move |event: MouseEvent| {
                            event.prevent_default();
                            on_select.emit(choice_id.clone());
                            query.set(String::new());
                            open.set(false);
                        });
                        html! {
                            <li key={id.to_string()}>
                                <button type="button" role="option"
                                    id={format!("write-hanzi-set-option-{index}")}
                                    aria-selected={(props.selected.as_ref() == Some(&id)).to_string()}
                                    tabindex="-1"
                                    class={classes!("w-full", "rounded-lg", "px-3", "py-2", "text-left", "text-sm", "hover:bg-raised", (*highlighted == index).then_some("bg-accent-soft"))}
                                    onclick={on_choose}>
                                    <span class="block truncate font-medium">{&set.name}</span>
                                    <span class="text-xs text-muted">{format!("{} words", set.word_ids.len())}</span>
                                </button>
                            </li>
                        }
                    })}
                    if filtered.is_empty() {
                        <li class="px-3 py-2 text-sm text-muted">{"No matching sets"}</li>
                    }
                </ul>
            }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_set_autocomplete_filters_large_collections() {
        let sets: Vec<_> = (0..100).map(|index| UserWordSet {
            id: format!("{index:032x}").parse().expect("test ID"),
            name: format!("Course {index:03}"),
            word_ids: Vec::new(),
            source: None,
        }).collect();
        assert_eq!(matching_word_sets(&sets, "course").len(), 40);
        assert_eq!(matching_word_sets(&sets, "Course 089").len(), 1);
        assert_eq!(matching_word_sets(&sets, " Course 089 ").len(), 1);
        assert!(matching_word_sets(&sets, "missing").is_empty());
    }
}
