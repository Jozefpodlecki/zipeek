use zipeek_application::dictionary::*;
use std::rc::Rc;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::*;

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
        <OptionList
            id="browse-filter-suggestions"
            data={DataAttributes::default().with("data-component", "browse-filter-suggestions").with("data-state", "visible")}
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
                    <OptionItem
                        key={format!("{:?}", choice.filter())}
                        id={format!("browse-filter-option-{index}")}
                        selected={selected}
                    >
                        <Button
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
                            on_click={on_choose}
                            data={DataAttributes::default().with("data-action", "choose-browse-filter")}
                        >
                            <>{choice.label()}</>
                        </Button>
                    </OptionItem>
                }
            })}
        </OptionList>
    }
}
