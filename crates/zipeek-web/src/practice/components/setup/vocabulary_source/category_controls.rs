use web_sys::KeyboardEvent;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CategorySuggestionsProps {
    pub suggestions: Vec<String>,
    pub selected_categories: Vec<String>,
    pub on_choose: Callback<String>,
}

#[function_component(CategorySuggestions)]
pub fn category_suggestions(props: &CategorySuggestionsProps) -> Html {
    html! {
        <div
            data-component="practice-category-suggestions"
            data-category-suggestions=""
            class="flex max-h-64 flex-wrap content-start gap-2 overflow-y-auto rounded-lg border border-line/60 bg-surface/60 p-3"
            aria-label="Available categories"
        >
            {for props.suggestions.iter()
                .filter(|category| !props.selected_categories.contains(*category))
                .take(64)
                .map(|category| {
                    let selected_category = category.clone();
                    let on_choose = props.on_choose.clone();
                    let on_click = Callback::from(move |_: MouseEvent| {
                        on_choose.emit(selected_category.clone());
                    });
                    html! {
                        <button
                            type="button"
                            key={category.clone()}
                            data-action="choose-practice-category"
                            class="min-h-9 rounded-lg border border-line bg-raised px-3 text-sm hover:border-accent"
                            onclick={on_click}
                        >
                            {category.clone()}
                        </button>
                    }
                })}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct CategorySearchInputProps {
    pub value: String,
    pub exact_match: bool,
    pub on_input: Callback<InputEvent>,
    pub on_keydown: Callback<KeyboardEvent>,
    pub on_add: Callback<MouseEvent>,
}

#[function_component(CategorySearchInput)]
pub fn category_search_input(props: &CategorySearchInputProps) -> Html {
    html! {
        <div
            data-component="practice-category-search-input"
            data-state={if props.exact_match { "match" } else { "no-match" }}
            class="flex flex-wrap gap-2"
        >
            <input
                id="practice-category-input"
                data-category-input=""
                type="text"
                value={props.value.clone()}
                oninput={props.on_input.clone()}
                onkeydown={props.on_keydown.clone()}
                placeholder="Filter the category list…"
                aria-label="Filter available categories"
                class="min-h-11 min-w-0 flex-1 rounded-lg border border-line bg-raised px-3 focus-visible:outline-offset-2 focus-visible:outline-1 focus-visible:outline-brand-action"
            />
            <button
                type="button"
                data-category-add=""
                data-action="add-practice-category"
                disabled={!props.exact_match}
                onclick={props.on_add.clone()}
                class="min-h-11 rounded-lg border border-line bg-raised px-4 text-sm font-semibold disabled:opacity-50"
            >
                {"Add exact match"}
            </button>
        </div>
    }
}
