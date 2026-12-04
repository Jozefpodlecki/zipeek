use super::filters::FilterChoice;
use web_sys::HtmlElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BrowseFilterSuggestionsProps {
    pub choices: Vec<FilterChoice>,
    pub highlighted: usize,
    pub visible: bool,
    pub on_choose: Callback<FilterChoice>,
}

#[function_component(BrowseFilterSuggestions)]
pub fn browse_filter_suggestions(props: &BrowseFilterSuggestionsProps) -> Html {
    let highlighted_option = use_node_ref();
    let list = use_node_ref();
    {
        let highlighted_option = highlighted_option.clone();
        let list = list.clone();
        use_effect_with((props.highlighted, props.visible), move |(_, visible)| {
            if *visible {
                if let (Some(option), Some(list)) = (
                    highlighted_option.cast::<HtmlElement>(),
                    list.cast::<HtmlElement>(),
                ) {
                    let top = option.offset_top();
                    let bottom = top + option.offset_height();
                    let scroll = list.scroll_top();
                    let height = list.client_height();
                    if top < scroll {
                        list.set_scroll_top(top);
                    } else if bottom > scroll + height {
                        list.set_scroll_top(bottom - height);
                    }
                }
            }
        });
    }
    if !props.visible || props.choices.is_empty() {
        return Html::default();
    }

    html! {
        <ul
            ref={list}
            id="browse-filter-suggestions"
            data-component="browse-filter-suggestions"
            data-state="visible"
            role="listbox"
            class="absolute inset-x-0 top-full z-30 mt-1 max-h-72 overflow-y-auto rounded-xl border border-line bg-canvas p-1 shadow-xl"
        >
            {for props.choices.iter().enumerate().map(|(index, choice)| {
                let selected = index == props.highlighted;
                let on_choose = {
                    let callback = props.on_choose.clone();
                    let choice = choice.clone();
                    Callback::from(move |_| callback.emit(choice.clone()))
                };
                html! {
                    <li
                        key={format!("{}-{}", choice.field, choice.value)}
                        ref={if selected { highlighted_option.clone() } else { NodeRef::default() }}
                        role="option"
                        id={format!("browse-filter-option-{index}")}
                        aria-selected={selected.to_string()}
                    >
                        <button
                            type="button"
                            data-action="choose-browse-filter"
                            class={classes!(
                                "w-full",
                                "rounded-lg",
                                "px-3",
                                "py-2",
                                "text-left",
                                "text-sm",
                                "hover:bg-accent-soft",
                                selected.then_some("bg-accent-soft"),
                            )}
                            onclick={on_choose}
                        >
                            {&choice.label}
                        </button>
                    </li>
                }
            })}
        </ul>
    }
}
