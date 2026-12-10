use web_sys::KeyboardEvent;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::TextField;
use zipeek_ui::layout::FlowStyle;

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
                        <Button key={category.clone()} class="min-h-9 rounded-lg border border-line bg-raised px-3 text-sm hover:border-accent" on_click={on_click} data={DataAttributes::default().with("data-action", "choose-practice-category")}>
                            <>{category.clone()}</>
                        </Button>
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
            class={FlowStyle::WrappingRow.class()}
        >
            <TextField
                id="practice-category-input"
                value={props.value.clone()}
                on_input={props.on_input.clone()}
                on_keydown={props.on_keydown.clone()}
                placeholder="Filter the category list…"
                label="Filter available categories"
                class="min-h-11 min-w-0 flex-1 rounded-lg border border-line bg-raised px-3 focus-visible:outline-offset-2 focus-visible:outline-1 focus-visible:outline-brand-action"
                data={DataAttributes::default().with("data-category-input", "")}
            />
            <Button disabled={!props.exact_match} on_click={props.on_add.clone()} class="min-h-11 rounded-lg border border-line bg-raised px-4 text-sm font-semibold disabled:opacity-50" data={DataAttributes::default().with("data-category-add", "").with("data-action", "add-practice-category")}>
                {"Add exact match"}
            </Button>
        </div>
    }
}
