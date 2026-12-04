use crate::dictionary::filter_catalogue::{FilterChoice, FilterChoices};
use std::rc::Rc;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BrowseFilterSuggestionsProps {
    pub choices: Rc<FilterChoices>,
    pub highlighted: usize,
    pub visible: bool,
    pub on_choose: Callback<FilterChoice>,
}

#[function_component(BrowseFilterSuggestions)]
pub fn browse_filter_suggestions(props: &BrowseFilterSuggestionsProps) -> Html {
    if !props.visible || props.choices.is_empty() {
        return Html::default();
    }

    html! {
        <ul
            id="browse-filter-suggestions"
            data-component="browse-filter-suggestions"
            data-state="visible"
            role="listbox"
            class="relative mt-1 rounded-lg border border-line bg-canvas p-1"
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
                        key={format!("{:?}", choice.filter())}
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
                            {choice.label()}
                        </button>
                    </li>
                }
            })}
        </ul>
    }
}
