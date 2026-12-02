mod filters;
mod suggestions;
use self::filters::{FilterChoice, apply_choice, filter_choices, selected_hsk};
use self::suggestions::BrowseFilterSuggestions;
use crate::hooks::use_browse;
use gloo::timers::callback::Timeout;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
#[cfg(test)]
use zipeek_core::{Hsk2Level, Hsk3Level, HskLevel};

use crate::reducers::browse::{BrowseInput, SearchMode};

fn next_highlight(current: usize, count: usize, down: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if down {
        (current + 1) % count
    } else {
        (current + count - 1) % count
    }
}

#[cfg(test)]
mod navigation_tests {
    use super::next_highlight;

    #[test]
    fn highlight_wraps_and_handles_empty_options() {
        assert_eq!(next_highlight(2, 3, true), 0);
        assert_eq!(next_highlight(0, 3, false), 2);
        assert_eq!(next_highlight(0, 0, true), 0);
        assert_eq!(next_highlight(0, 0, false), 0);
        assert_eq!(next_highlight(0, 1, true), 0);
        assert_eq!(next_highlight(0, 1, false), 0);
    }
}

#[function_component(BrowseSearchForm)]
pub(crate) fn browse_search_form() -> Html {
    let state = use_browse();
    let filter_text = use_state(String::new);
    let focused = use_state(|| false);
    let highlighted = use_state(|| 0usize);
    let filter_input = use_node_ref();
    {
        let filter_input = filter_input.clone();
        use_effect_with(*focused, move |open| {
            if *open {
                if let Some(input) = filter_input.cast::<HtmlInputElement>() { let _ = input.focus(); }
            }
        });
    }
    let normalized_filter = filter_text.trim().to_lowercase();
    let filter_options: Vec<_> = filter_choices()
        .into_iter()
        .filter(|choice| {
            normalized_filter.is_empty()
                || choice.label.to_lowercase().contains(&normalized_filter)
                || choice.value.to_lowercase().contains(&normalized_filter)
        })
        .collect();
    let on_query = {
        let state = state.clone();
        let focused = focused.clone();
        Callback::from(move |event: InputEvent| {
            focused.set(false);
            state.set_input(BrowseInput::QueryText(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ))
        })
    };
    let on_filter_input = {
        let filter_text = filter_text.clone();
        let highlighted = highlighted.clone();
        Callback::from(move |event: InputEvent| {
            filter_text.set(event.target_unchecked_into::<HtmlInputElement>().value());
            highlighted.set(0);
        })
    };
    let on_filter_key = {
        let highlighted = highlighted.clone();
        let filter_options = filter_options.clone();
        let state = state.clone();
        let filter_text = filter_text.clone();
        let focused = focused.clone();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowDown" => {
                event.prevent_default();
                if !filter_options.is_empty() {
                    highlighted.set(next_highlight(*highlighted, filter_options.len(), true));
                }
            }
            "ArrowUp" => {
                event.prevent_default();
                if !filter_options.is_empty() {
                    highlighted.set(next_highlight(*highlighted, filter_options.len(), false));
                }
            }
            "Enter" => {
                if let Some(choice) =
                    filter_options.get((*highlighted).min(filter_options.len().saturating_sub(1)))
                {
                    event.prevent_default();
                    apply_choice(&state, choice);
                    filter_text.set(String::new());
                    highlighted.set(0);
                    focused.set(false);
                }
            }
            "Escape" => {
                focused.set(false);
                filter_text.set(String::new());
            }
            _ => (),
        })
    };
    let on_filter_focus = {
        let focused = focused.clone();
        Callback::from(move |_| focused.set(true))
    };
    let last_query = use_mut_ref(|| state.query_text.clone());
    {
        let state = state.clone();
        let last_query = last_query.clone();
        let dependencies = (
            state.query_text.clone(),
            state.field.clone(),
            state.hsk.clone(),
            state.pos.clone(),
            state.category.clone(),
        );
        use_effect_with(dependencies, move |(query, _, _, _, _)| {
            let delay = if *last_query.borrow() != *query {
                180
            } else {
                0
            };
            *last_query.borrow_mut() = query.clone();
            let timeout = (state.blocked.is_none() && state.search_request(SearchMode::CurrentPage) != state.request).then(|| Timeout::new(delay, move || state.submit_search(SearchMode::FirstPage)));
            move || drop(timeout)
        });
    }
    let has_filters = state.field != "all"
        || !state.hsk.is_empty()
        || !state.pos.is_empty()
        || !state.category.is_empty();
    let clear = {
        let state = state.clone();
        let filter_text = filter_text.clone();
        Callback::from(move |_| {
            state.clear_filters();
            filter_text.set(String::new());
        })
    };
    let chips: Vec<(String, &'static str)> = [
        (
            if state.field != "all" {
                format!("Search: {}", state.field)
            } else {
                String::new()
            },
            "field",
        ),
        (
            selected_hsk(&state.hsk)
                .map(|_| format!("HSK {}", state.hsk.replace(':', " · ")))
                .unwrap_or_default(),
            "hsk",
        ),
        (
            if state.pos.is_empty() {
                String::new()
            } else {
                state.pos.clone()
            },
            "pos",
        ),
        (
            if state.category.is_empty() {
                String::new()
            } else {
                state.category.clone()
            },
            "category",
        ),
    ]
    .into_iter()
    .filter(|(label, _)| !label.is_empty())
    .collect();
    let on_choose_suggestion = {
        let state = state.clone();
        let filter_text = filter_text.clone();
        let highlighted = highlighted.clone();
        let focused = focused.clone();
        Callback::from(move |choice: FilterChoice| {
            apply_choice(&state, &choice);
            filter_text.set(String::new());
            highlighted.set(0);
            focused.set(false);
        })
    };
    let clear_filters_action = {
        if has_filters {
            html! {
                <button
                    data-browse-clear=""
                    data-action="clear-browse-filters"
                    type="button"
                    aria-label="Clear all filters"
                    title="Clear all filters"
                    class="absolute right-1 top-0 inline-flex size-9 items-center justify-center rounded-lg text-muted hover:bg-accent-soft hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                    onclick={clear}
                >
                    <Icon
                        data={IconData::LUCIDE_X}
                        width="18px"
                        height="18px"
                    />
                </button>
            }
        } else {
            Html::default()
        }
    };

    let toggle_filters = {
        let focused = focused.clone();
        Callback::from(move |_| focused.set(!*focused))
    };
    let close_filters = { let focused = focused.clone(); Callback::from(move |_| focused.set(false)) };
    html! {
        <section
            data-component="browse-search-form"
            data-state={if *focused { "suggesting" } else { "idle" }}
            class="relative flex flex-col gap-2 rounded-xl border border-line bg-surface p-3"
        >
            <div class="flex items-center gap-2">
            <label class="relative flex flex-1 items-center">
                <span class="absolute left-3 text-muted"><Icon data={IconData::LUCIDE_SEARCH} width="18px" height="18px" /></span>
                <input
                    data-browse-query=""
                    type="search"
                    aria-label="Search dictionary"
                    class="min-h-12 w-full rounded-lg border border-line bg-surface pl-10 pr-3 text-base"
                    value={state.query_text.clone()}
                    oninput={on_query}
                    onfocus={close_filters}
                    placeholder="Hanzi, pinyin or English"
                    maxlength="128"
                />
            </label>
            <button type="button" class="grid size-12 place-items-center rounded-lg border border-line" aria-label="Filters" title="Filters" data-browse-filter-toggle="" aria-expanded={(*focused).to_string()} onclick={toggle_filters}>
                <Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="20px" height="20px" />
            </button>
            </div>
            <div class="absolute inset-x-3 top-[3.75rem] z-30 rounded-lg border border-line bg-canvas p-2 shadow-xl" hidden={!*focused}>
                <label
                    class="flex flex-col gap-1 text-xs text-muted"
                >

                    <input
                        ref={filter_input}
                        data-browse-filter-autocomplete=""
                        data-action="search-browse-filters"
                        type="text"
                        role="combobox"
                        aria-label="Add dictionary filter"
                        aria-autocomplete="list"
                        aria-expanded={(*focused).to_string()}
                        aria-controls="browse-filter-suggestions"
                        aria-activedescendant={if *focused && !filter_options.is_empty() { format!("browse-filter-option-{}", *highlighted) } else { String::new() }}
                        class="min-h-11 w-full rounded-lg border border-line bg-canvas px-4 pr-12 text-sm"
                        value={(*filter_text).clone()}
                        oninput={on_filter_input}
                        onkeydown={on_filter_key}
                        onfocus={on_filter_focus}
                        placeholder="Try HSK 3, noun, animals or English…"
                    />
                </label>
                <BrowseFilterSuggestions
                    choices={filter_options.clone()}
                    highlighted={*highlighted}
                    visible={*focused}
                    on_choose={on_choose_suggestion}
                />
            </div>
            <div
                class="relative flex h-9 items-center gap-2 overflow-x-auto pr-10"
            >
                {clear_filters_action}
                {for chips.into_iter().map(|(label,kind)| {
                    let state = state.clone();
                    let on_remove_filter = Callback::from(move |_| {
                        let action = match kind {
                            "field" => BrowseInput::Field("all".to_owned()),
                            "hsk" => BrowseInput::Hsk(String::new()),
                            "pos" => BrowseInput::PartOfSpeech(String::new()),
                            _ => BrowseInput::Category(String::new()),
                        };
                        state.set_input(action);
                    });
                    html! {
                        <button
                            key={kind}
                            type="button"
                            data-action="remove-browse-filter"
                            class="shrink-0 rounded-full border border-accent bg-accent-soft px-3 py-1.5 text-xs font-semibold text-accent"
                            aria-label={format!("Remove {label}")}
                            onclick={on_remove_filter}
                        >
                            {format!("{label} ×")}
                        </button>}
                })}

            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use zipeek_core::HskSystem;

    use super::*;
    #[test]
    fn hsk_selector_rejects_invalid_levels() {
        assert_eq!(selected_hsk("2:1"), Some(HskLevel::Hsk2(Hsk2Level::One)));
        assert_eq!(
            selected_hsk("3:7"),
            Some(HskLevel::Hsk3(Hsk3Level::SevenToNine))
        );
        assert_eq!(selected_hsk("2:7"), None);
    }
    #[test]
    fn browse_filter_catalog_matches_canonical_hsk_levels() {
        let choices = filter_choices();
        for system in HskSystem::ALL {
            for level in system.levels() {
                let value = format!("{}:{}", system.code(), level.as_i32());
                let choice = choices
                    .iter()
                    .find(|item| item.field == "hsk" && item.value == value)
                    .expect("every supported HSK level must be selectable");
                assert_eq!(choice.label, level.badge_label());
                assert_eq!(selected_hsk(&choice.value), Some(*level));
            }
        }
        assert_eq!(
            choices.iter().filter(|item| item.field == "hsk").count(),
            13
        );
    }

    #[test]
    fn autocomplete_has_distinct_taxonomy_and_lexical_choices() {
        let choices = filter_choices();
        assert!(
            choices
                .iter()
                .any(|choice| choice.field == "category" && choice.value == "nature")
        );
        assert!(
            choices
                .iter()
                .any(|choice| choice.field == "hsk" && choice.value == "3:7")
        );
        assert!(
            choices
                .iter()
                .any(|choice| choice.field == "field" && choice.value == "english")
        );
    }
}
