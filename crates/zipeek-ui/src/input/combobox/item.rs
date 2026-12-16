use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OptionItemProps {
    pub selected: bool,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    pub children: Children,
}

#[function_component(OptionItem)]
pub fn option_item(props: &OptionItemProps) -> Html {
    html! {
        <li
            role="option"
            data-part="option"
            data-selected={props.selected.to_string()}
            id={props.id.clone()}
            aria-selected={props.selected.to_string()}
        >
            {for props.children.iter()}
        </li>
    }
}
