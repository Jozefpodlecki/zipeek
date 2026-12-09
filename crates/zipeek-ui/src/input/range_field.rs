use crate::input::NumberField;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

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
}

#[function_component(ConfigRangeField)]
pub fn config_range_field(props: &ConfigRangeFieldProps) -> Html {
    let min = props.min;
    let max = props.max.max(min);
    let step = props.step.max(1);
    let value = props.value.clamp(min, max);
    let fill = if max > min {
        100.0 * (value - min) as f64 / (max - min) as f64
    } else {
        100.0
    };
    let slider_id = props.slider_id.clone();
    let on_slider_input = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: InputEvent| {
            let element: HtmlInputElement = event.target_unchecked_into();
            if let Ok(value) = element.value().parse::<usize>() {
                on_change.emit(value.clamp(min, max));
            }
        })
    };
    let on_number_change = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: Event| {
            let element: HtmlInputElement = event.target_unchecked_into();
            if let Ok(next) = element.value().parse::<i64>() {
                let next = next.clamp(min as i64, max as i64) as usize;
                element.set_value(&next.to_string());
                on_change.emit(next);
            } else {
                element.set_value(&value.to_string());
            }
        })
    };

    html! {
        <div class={classes!("min-w-0", if props.compact { "p-1.5" } else { "p-2" })}>
            <div class="flex items-center justify-between gap-3">
                <label for={slider_id.clone()} class="inline-flex min-w-0 items-center gap-2 text-sm font-medium text-ink">
                    <Icon data={props.icon} width="16px" height="16px" />
                    <span class="truncate">{&props.label}</span>
                </label>
                <NumberField
                    inputmode="numeric"
                    value={value.to_string()}
                    min={min.to_string()}
                    max={max.to_string()}
                    step={step.to_string()}
                    on_change={on_number_change}
                    label={format!("{} exact value", props.label)}
                    class="w-20 shrink-0 rounded-lg border border-line bg-surface px-2 py-1.5 text-right text-sm font-semibold tabular-nums text-ink [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:m-0 [&::-webkit-outer-spin-button]:m-0 focus-visible:outline-2 focus-visible:outline-accent"
                />
            </div>
            <div class="relative mt-1 flex h-5 items-center">
                <div class="pointer-events-none absolute inset-x-0 h-1.5 overflow-hidden rounded-full bg-raised">
                    <div class="h-full rounded-full bg-accent transition-[width] duration-100 motion-reduce:transition-none"
                        style={format!("width: {fill:.2}%")} />
                </div>
                <input id={slider_id} type="range"
                    min={min.to_string()} max={max.to_string()} step={step.to_string()}
                    value={value.to_string()} oninput={on_slider_input}
                    aria-label={props.label.clone()}
                    class="relative z-10 h-5 w-full cursor-theme-pointer appearance-none bg-transparent focus-visible:outline-2 focus-visible:outline-accent [&::-webkit-slider-runnable-track]:h-5 [&::-webkit-slider-runnable-track]:bg-transparent [&::-moz-range-track]:h-5 [&::-moz-range-track]:bg-transparent [&::-webkit-slider-thumb]:mt-0.5 [&::-webkit-slider-thumb]:size-4 [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border-[3px] [&::-webkit-slider-thumb]:border-accent [&::-webkit-slider-thumb]:bg-surface [&::-webkit-slider-thumb]:shadow-sm [&::-moz-range-thumb]:size-3 [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-[3px] [&::-moz-range-thumb]:border-accent [&::-moz-range-thumb]:bg-surface" />
            </div>
        </div>
    }
}
