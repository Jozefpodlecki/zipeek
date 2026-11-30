use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct RangeFieldProps {
    pub(super) label: AttrValue,
    pub(super) min: usize,
    pub(super) max: usize,
    pub(super) step: usize,
    pub(super) value: usize,
    pub(super) on_change: Callback<usize>,
}

#[function_component(RangeField)]
pub(super) fn range_field(props: &RangeFieldProps) -> Html {
    let oninput = {
        let on_change = props.on_change.clone();
        Callback::from(move |event: InputEvent| {
            let element: HtmlInputElement = event.target_unchecked_into();
            if let Ok(value) = element.value().parse::<usize>() {
                on_change.emit(value);
            }
        })
    };
    html! {
        <label class="block space-y-2 rounded-xl border border-line bg-raised p-3">
            <span class="flex items-center justify-between gap-3 text-sm font-medium text-ink">
                <span>{&props.label}</span>
                <span class="tabular-nums">{props.value}</span>
            </span>
            <input
                type="range"
                min={props.min.to_string()}
                max={props.max.to_string()}
                step={props.step.to_string()}
                value={props.value.to_string()}
                oninput={oninput}
                class="w-full accent-accent"
            />
        </label>
    }
}

