use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct GrammarSuggestionsProps {
    pub patterns: Vec<(String, String, String)>,
    pub active_index: usize,
    pub on_select: Callback<String>,
}

#[function_component(GrammarSuggestions)]
pub(super) fn grammar_suggestions(props: &GrammarSuggestionsProps) -> Html {
    html! {
        <div
            id="grammar-search-options"
            role="listbox"
            data-component="grammar-suggestions"
            aria-label="Grammar suggestions"
            class="absolute left-0 right-0 top-full z-30 mt-1 max-h-48 overflow-y-auto rounded-lg border border-line bg-surface p-1 shadow-xl"
        >
            {for props.patterns.iter().enumerate().map(|(index, (id, pattern, course))| {
                let selection = pattern.clone();
                let on_select = props.on_select.clone();
                let onclick = Callback::from(move |_: MouseEvent| {
                    on_select.emit(selection.clone());
                });
                let selected = props.active_index == index;
                html! {
                    <div
                        id={format!("grammar-option-{id}")}
                        key={id.clone()}
                        role="option"
                        data-action="choose-grammar-suggestion"
                        aria-selected={selected.to_string()}
                        onclick={onclick}
                        class={classes!(
                            "flex", "min-h-9", "items-center", "justify-between", "gap-2",
                            "rounded-md", "px-2", "text-left", "text-sm", "cursor-pointer",
                            if selected { "bg-raised" } else { "hover:bg-raised" },
                        )}
                    >
                        <span class="truncate">{pattern.clone()}</span>
                        <span class="shrink-0 text-xs text-muted">{course.clone()}</span>
                    </div>
                }
            })}
        </div>
    }
}
