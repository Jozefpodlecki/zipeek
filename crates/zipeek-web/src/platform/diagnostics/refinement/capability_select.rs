use super::FIELD;
use std::iter::once;
use yew::prelude::*;
use zipeek_db::refinement::RefinementCapability;
use zipeek_ui::input::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub value: Option<RefinementCapability>,
    pub on_change: Callback<Option<RefinementCapability>>,
}

#[function_component(CapabilitySelect)]
pub fn capability_select(props: &Props) -> Html {
    let options = once(SelectOption::new("", "All capabilities"))
        .chain(RefinementCapability::ALL.into_iter().map(|stage| {
            SelectOption::new(stage.code(), stage.label())
        }))
        .collect::<Vec<_>>();
    let on_change = {
        let on_change = props.on_change.clone();
        Callback::from(move |value: AttrValue| {
            on_change.emit(RefinementCapability::from_code(value.as_str()));
        })
    };
    html! {
        <SelectField
            class={FIELD}
            label="Refinement capability"
            value={props.value.map_or("", RefinementCapability::code)}
            {options}
            {on_change}
        />
    }
}
