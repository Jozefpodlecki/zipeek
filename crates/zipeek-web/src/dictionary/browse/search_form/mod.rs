mod suggestions;
use self::suggestions::BrowseFilterSuggestions;
use crate::dictionary::filter_catalogue::{FilterCatalogue, FilterChoice, apply_choice};
use crate::dictionary::hooks::use_browse;
use crate::dictionary::state::BrowseFilter;
use crate::dictionary::use_word_query_service;
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::dictionary::state::BrowseInput;
use crate::dictionary::state::SearchMode;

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

#[function_component(BrowseSearchForm)]
pub fn browse_search_form() -> Html {
    let state = use_browse();
    let filter_text = use_state(String::new);
    let focused = use_state(|| false);
    let highlighted = use_state(|| 0usize);
    let filter_input = use_node_ref();
    {
        let filter_input = filter_input.clone();
        use_effect_with(*focused, move |open| {
            if *open {
                if let Some(input) = filter_input.cast::<HtmlInputElement>() {
                    let _ = input.focus();
                }
            }
        });
    }
    let service = use_word_query_service();
    let metadata = use_state(|| None::<Result<Rc<FilterCatalogue>, String>>);
    let metadata_revision = use_state(|| 0_u64);
    {
        let metadata = metadata.clone();
        use_effect_with((service, *metadata_revision), move |(service, revision)| {
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            let service = service.clone();
            metadata.set(None);
            let retry = *revision > 0;
            spawn_local(async move {
                let result = service
                    .filter_catalogue(retry)
                    .await
                    .map_err(|error| error.to_string());
                if pending.get() {
                    metadata.set(Some(result));
                }
            });
            move || alive.set(false)
        });
    }
    let retry_metadata = {
        let revision = metadata_revision.clone();
        Callback::from(move |_| revision.set((*revision).wrapping_add(1)))
    };
    let catalogue = match &*metadata {
        Some(Ok(catalogue)) => Some(catalogue.clone()),
        _ => None,
    };
    let selected = state.snapshot().filters.selected();
    let filter_options = use_memo(
        (catalogue.clone(), (*filter_text).clone(), selected.clone()),
        |(catalogue, query, selected)| match catalogue {
            Some(catalogue) => catalogue.search(query, selected),
            None => Default::default(),
        },
    );
    let active_highlight = (*highlighted).min(filter_options.len().saturating_sub(1));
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
                    highlighted.set(next_highlight(active_highlight, filter_options.len(), true));
                }
            }
            "ArrowUp" => {
                event.prevent_default();
                if !filter_options.is_empty() {
                    highlighted.set(next_highlight(
                        active_highlight,
                        filter_options.len(),
                        false,
                    ));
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
    let last_query = use_mut_ref(|| state.snapshot().query_text.clone());
    {
        let state = state.clone();
        let last_query = last_query.clone();
        let dependencies = (
            state.snapshot().query_text.clone(),
            state.snapshot().filters.clone(),
        );
        use_effect_with(dependencies, move |(query, _)| {
            let delay = if *last_query.borrow() != *query {
                180
            } else {
                0
            };
            *last_query.borrow_mut() = query.clone();
            let timeout = (state.snapshot().blocked.is_none()
                && state.snapshot().search_request(SearchMode::CurrentPage)
                    != state.snapshot().request)
                .then(|| Timeout::new(delay, move || state.submit_search(SearchMode::FirstPage)));
            move || drop(timeout)
        });
    }
    let has_filters = !selected.is_empty();
    let clear = {
        let state = state.clone();
        let filter_text = filter_text.clone();
        Callback::from(move |_| {
            state.clear_filters();
            filter_text.set(String::new());
        })
    };
    let chips: Vec<_> = selected
        .into_iter()
        .map(|filter| {
            let label = catalogue
                .as_ref()
                .and_then(|catalogue| catalogue.label(&filter))
                .map(str::to_owned)
                .unwrap_or_else(|| match &filter {
                    BrowseFilter::Field(value) => format!("{value:?}"),
                    BrowseFilter::EntryType(value) => value.label().to_owned(),
                    BrowseFilter::Hsk(value) => value.badge_label(),
                    BrowseFilter::PartOfSpeech(value)
                    | BrowseFilter::Category(value)
                    | BrowseFilter::ExpressionSubtype(value) => value.clone(),
                });
            (label, filter)
        })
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
    let close_filters = {
        let focused = focused.clone();
        Callback::from(move |_| focused.set(false))
    };
    html! {
        <section
            data-component="browse-search-form"
            data-filter-catalogue-state={match &*metadata { None => "loading", Some(Ok(_)) => "ready", Some(Err(_)) => "failed" }}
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
                    value={state.snapshot().query_text.clone()}
                    oninput={on_query}
                    onfocus={close_filters}
                    placeholder="Hanzi, pinyin or English"
                    maxlength="128"
                />
            </label>
            <button type="button" class={classes!("grid", "size-12", "place-items-center", "rounded-lg", "border", if has_filters { "border-accent bg-accent-soft text-accent" } else { "border-line" })} aria-label="Filters" title={format!("Filters · {} entries", state.snapshot().total)} data-browse-filter-toggle="" aria-expanded={(*focused).to_string()} onclick={toggle_filters}>
                <Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="20px" height="20px" />
            </button>
            </div>
            <div class="relative rounded-lg border border-line bg-canvas p-2" hidden={!*focused}>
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
                        aria-activedescendant={if *focused && !filter_options.is_empty() { format!("browse-filter-option-{active_highlight}") } else { String::new() }}
                        class="min-h-11 w-full rounded-lg border border-line bg-canvas px-4 pr-12 text-sm"
                        value={(*filter_text).clone()}
                        oninput={on_filter_input}
                        onkeydown={on_filter_key}
                        onfocus={on_filter_focus}
                        placeholder="Try idioms, proverbs, HSK 3 or noun…"
                    />
                </label>
                if metadata.is_none() {
                    <p role="status" class="text-xs text-muted">{"Loading dictionary categories and grammatical filters…"}</p>
                } else if let Some(Err(error)) = &*metadata {
                    <p role="alert" class="text-xs text-muted">{error}</p>
                    <button type="button" data-filter-catalogue-retry="" class="text-sm text-accent" onclick={retry_metadata}>{"Retry dictionary filter catalogue"}</button>
                }
                <BrowseFilterSuggestions
                    choices={filter_options.clone()}
                    highlighted={active_highlight}
                    visible={*focused}
                    on_choose={on_choose_suggestion}
                />
            </div>
            <div
                hidden={!has_filters}
                class={classes!("relative", "flex", "items-center", "gap-2", "overflow-x-auto", has_filters.then_some("min-h-9 pr-10"))}
            >
                {clear_filters_action}
                {for chips.into_iter().map(|(label,filter)| {
                    let key = format!("{filter:?}");
                    let state = state.clone();
                    let on_remove_filter = Callback::from(move |_| {
                        state.set_input(BrowseInput::RemoveFilter(filter.clone()));
                    });
                    html! {
                        <button
                            key={key}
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
