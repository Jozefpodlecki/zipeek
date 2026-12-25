use super::*;
use crate::attributes::DataAttributes;
use crate::button::Button;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Properties, PartialEq)]
pub struct ChoiceCardProps {
    pub label: AttrValue,
    pub selected: bool,
    #[prop_or_default]
    pub disabled: bool,
    pub on_select: Callback<()>,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub show_check: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(ChoiceCard)]
pub fn choice_card(props: &ChoiceCardProps) -> Html {
    let class = classes!(
        CONFIG_CHOICE_CLASS,
        if props.compact {
            CONFIG_COMPACT_CLASS
        } else {
            "text-left"
        }
    );
    let on_click = props.on_select.reform(|_: MouseEvent| ());
    html! {
        <Button
            {class}
            disabled={props.disabled}
            pressed={props.selected.to_string()}
            data={props.data.clone()}
            {on_click}
        >
            <ChoiceContent
                label={props.label.clone()}
                description={props.description.clone()}
                icon={props.icon}
                selected={props.selected}
                show_check={props.show_check}
            />
        </Button>
    }
}
