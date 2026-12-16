use super::{ChoiceCard, ConfigLayout, ConfigOptionGroup, ConfigSection};
use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NumberPickerProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    pub min: u8,
    pub max: u8,
    pub selected: u8,
    pub on_change: Callback<u8>,
    #[prop_or_default]
    pub marker: Option<&'static str>,
}

#[function_component(NumberPicker)]
pub fn number_picker(props: &NumberPickerProps) -> Html {
    html! {
        <ConfigSection
            label={props.label.clone()}
            description={props.description.clone()}
        >
            <ConfigOptionGroup layout={ConfigLayout::Segments}>
                {for (props.min..=props.max).map(|number| {
                    let label = number.to_string();
                    let mut data = DataAttributes::default().with("data-config-choice", label.clone());
                    if let Some(marker) = props.marker {
                        data = data.with(marker, label.clone());
                    }
                    let selected = props.selected == number;
                    let on_select = props.on_change.reform(move |()| number);
                    html! {
                        <ChoiceCard
                            key={number}
                            {label}
                            {selected}
                            {data}
                            {on_select}
                            compact={true}
                        />
                    }
                })}
            </ConfigOptionGroup>
        </ConfigSection>
    }
}
