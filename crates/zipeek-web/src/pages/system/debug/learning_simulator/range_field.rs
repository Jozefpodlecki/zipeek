use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RangeFieldIcon {
    History,
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
    Exercise,
    Game,
}

impl RangeFieldIcon {
    fn icon(self) -> IconData {
        match self {
            Self::History => IconData::LUCIDE_CLOCK,
            Self::Vocabulary => IconData::LUCIDE_BOOK_OPEN,
            Self::Hanzi => IconData::LUCIDE_PENCIL,
            Self::Radical => IconData::LUCIDE_PUZZLE,
            Self::Grammar => IconData::LUCIDE_GRADUATION_CAP,
            Self::Exercise => IconData::LUCIDE_SLIDERS_HORIZONTAL,
            Self::Game => IconData::LUCIDE_GAMEPAD_2,
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct RangeFieldProps {
    pub(super) label: AttrValue,
    pub(super) icon: RangeFieldIcon,
    pub(super) min: usize,
    pub(super) max: usize,
    pub(super) step: usize,
    pub(super) value: usize,
    pub(super) on_change: Callback<usize>,
    #[prop_or_default]
    pub(super) compact: bool,
    #[prop_or_default]
    pub(super) field_id: AttrValue,
}

#[function_component(RangeField)]
pub(super) fn range_field(props: &RangeFieldProps) -> Html {
    let min = props.min;
    let max = props.max;
    let step = props.step.max(1);
    let fill = if max > min {
        100.0 * (props.value.saturating_sub(min)) as f64 / (max - min) as f64
    } else {
        100.0
    };
    let slider_id = format!("simulator-slider-{}", props.field_id);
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
            if let Ok(value) = element.value().parse::<usize>() {
                on_change.emit(value.clamp(min, max));
            }
        })
    };

    html! {
        <div data-simulator-range={props.field_id.clone()} class={classes!(
            "rounded-xl", "border", "border-line", "bg-raised", "transition-colors",
            if props.compact { "px-3 py-3" } else { "px-4 py-3.5" },
        )}>
            <div class="flex items-center justify-between gap-3">
                <label for={slider_id.clone()} class="inline-flex min-w-0 items-center gap-2 text-sm font-medium text-ink">
                    <Icon data={props.icon.icon()} width="16px" height="16px" />
                    <span class="truncate">{&props.label}</span>
                </label>
                <input type="number" inputmode="numeric" value={props.value.to_string()}
                    min={min.to_string()} max={max.to_string()} step={step.to_string()}
                    onchange={on_number_change} aria-label={format!("{} exact value", props.label)}
                    class="w-20 shrink-0 rounded-lg border border-line bg-surface px-2 py-1.5 text-right text-sm font-semibold tabular-nums text-ink focus-visible:outline-2 focus-visible:outline-accent" />
            </div>
            <div class="relative mt-3 flex h-5 items-center">
                <div class="pointer-events-none absolute inset-x-0 h-1.5 overflow-hidden rounded-full bg-surface">
                    <div class="h-full rounded-full bg-accent transition-[width] duration-100"
                        style={format!("width: {fill:.2}%")} />
                </div>
                <input id={slider_id} type="range"
                    min={min.to_string()} max={max.to_string()} step={step.to_string()}
                    value={props.value.to_string()} oninput={on_slider_input}
                    aria-label={props.label.clone()}
                    class="relative z-10 h-5 w-full cursor-pointer appearance-none bg-transparent focus-visible:outline-2 focus-visible:outline-accent [&::-webkit-slider-runnable-track]:h-5 [&::-webkit-slider-runnable-track]:bg-transparent [&::-moz-range-track]:h-5 [&::-moz-range-track]:bg-transparent [&::-webkit-slider-thumb]:mt-0.5 [&::-webkit-slider-thumb]:size-4 [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border-[3px] [&::-webkit-slider-thumb]:border-accent [&::-webkit-slider-thumb]:bg-surface [&::-webkit-slider-thumb]:shadow-sm [&::-moz-range-thumb]:size-3 [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-[3px] [&::-moz-range-thumb]:border-accent [&::-moz-range-thumb]:bg-surface" />
            </div>
        </div>
    }
}
