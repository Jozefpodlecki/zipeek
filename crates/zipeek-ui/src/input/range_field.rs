use super::*;
use crate::attributes::DataAttributes;
use web_sys::HtmlInputElement;
use yew::TargetCast;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct SliderProps {
    pub label: AttrValue,
    pub range: IntegerRange,
    pub value: u64,
    pub on_input: Callback<u64>,
    #[prop_or_default]
    pub on_change: Option<Callback<u64>>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Slider)]
pub fn slider(props: &SliderProps) -> Html {
    let range = props.range;
    let value = range.normalize(props.value);
    let disabled = props.disabled || range.min() == range.max();
    let fill = if range.max() > range.min() {
        100.0 * (value - range.min()) as f64 / (range.max() - range.min()) as f64
    } else {
        100.0
    };
    let oninput = {
        let on_input = props.on_input.clone();
        Callback::from(move |event: InputEvent| {
            if disabled {
                return;
            }
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                if let Ok(next) = input.value().parse::<u64>() {
                    on_input.emit(range.normalize(next));
                }
            }
        })
    };
    let onchange = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: Event| {
            if disabled {
                return;
            }
            if let (Some(on_change), Some(input)) =
                (&on_change, event.target_dyn_into::<HtmlInputElement>())
            {
                if let Ok(next) = input.value().parse::<u64>() {
                    on_change.emit(range.normalize(next));
                }
            }
        })
    };
    html! {
        <span
            data-ui="slider"
            data-disabled={disabled.to_string()}
            data-value={value.to_string()}
            style={format!("--slider-fill: {fill:.3}%")}
        >
            {props.data.apply(html! {
                <input
                    id={props.id.clone()}
                    type="range"
                    data-part="input"
                    min={range.min().to_string()}
                    max={range.max().to_string()}
                    step={range.step().to_string()}
                    value={value.to_string()}
                    aria-label={props.label.clone()}
                    {disabled}
                    {oninput}
                    {onchange}
                />
            })}
        </span>
    }
}

#[derive(Properties, PartialEq)]
pub struct ConfigRangeFieldProps {
    pub label: AttrValue,
    pub icon: IconData,
    pub min: usize,
    pub max: usize,
    pub step: usize,
    pub value: usize,
    pub on_change: Callback<usize>,
    #[prop_or_default]
    pub compact: bool,
    pub slider_id: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(ConfigRangeField)]
pub fn config_range_field(props: &ConfigRangeFieldProps) -> Html {
    let range = IntegerRange::new(props.min as u64, props.max as u64, props.step as u64);
    let value = range.normalize(props.value as u64);
    let on_change = props.on_change.reform(|value: u64| value as usize);
    html! {
        <div
            data-ui="config-range"
            data-variant={if props.compact { "compact" } else { "standard" }}
        >
            <div data-part="header">
                <label
                    for={props.slider_id.clone()}
                    data-part="label"
                >
                    <Icon
                        data={props.icon}
                        width="16px"
                        height="16px"
                    />
                    <span>{&props.label}</span>
                </label>
                <NumberField value={Some(value)} {range} normalize=true disabled={props.disabled}
                    update={NumberUpdate::Commit(on_change.clone())}
                    label={format!("{} exact value", props.label)} class="config-range-exact" />
            </div>
            <Slider
                id={props.slider_id.clone()}
                label={props.label.clone()}
                {range}
                {value}
                on_input={on_change}
                disabled={props.disabled}
            />
        </div>
    }
}
