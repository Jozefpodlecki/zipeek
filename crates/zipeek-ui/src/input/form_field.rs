use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FormFieldProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub error: AttrValue,
    pub children: Children,
}

#[function_component(FormField)]
pub fn form_field(props: &FormFieldProps) -> Html {
    html! {
        <label class="block space-y-2 text-sm font-semibold text-ink">
            <span>{&props.label}</span>
            if !props.description.is_empty() { <span class="block text-xs font-normal text-muted">{&props.description}</span> }
            {for props.children.iter()}
            if !props.error.is_empty() { <span class="block text-xs font-normal text-danger">{&props.error}</span> }
        </label>
    }
}
