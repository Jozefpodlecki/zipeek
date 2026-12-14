use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum OptionListKind {
    #[default]
    List,
    Block,
}

#[derive(Properties, PartialEq)]
pub struct OptionListProps {
    pub id: AttrValue,
    pub class: Classes,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub kind: OptionListKind,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub multiple: bool,
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub on_click: Option<Callback<MouseEvent>>,
    pub children: Children,
}

#[function_component(OptionList)]
pub fn option_list(props: &OptionListProps) -> Html {
    let tag = match props.kind {
        OptionListKind::List => "ul",
        OptionListKind::Block => "div",
    };
    props.data.apply(html! {
        <@{tag} id={props.id.clone()} role="listbox" aria-label={props.label.clone()}
            data-ui="option-list" data-part="listbox"
            aria-multiselectable={props.multiple.then_some("true")} aria-busy={props.busy.then_some("true")}
            onclick={props.on_click.clone()} class={props.class.clone()}>
            {for props.children.iter()}
        </@>
    })
}
