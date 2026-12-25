use yew::prelude::*;
use zipeek_ui::input::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct RecognitionDistributionProps {
    pub weights: [u8; 7],
    pub on_change: Callback<(usize, usize)>,
    pub on_preset: Callback<[u8; 7]>,
}

const PRESETS: [(&str, [u8; 7]); 3] = [
    ("Early", [55, 20, 10, 6, 4, 3, 2]),
    ("Balanced", [15, 15, 15, 15, 15, 15, 10]),
    ("Advanced", [5, 5, 10, 15, 20, 20, 25]),
];

#[function_component(RecognitionDistribution)]
pub fn recognition_distribution(props: &RecognitionDistributionProps) -> Html {
    html! {
        <section
            data-recognition-distribution=""
            class="space-y-3"
        >
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="space-y-1">
                    <h4 class="text-sm font-semibold text-ink">{"Recognition distribution"}</h4>
                    <p class={Typography::Caption.class()}>{"Share of items at each qualifying day. Editing a day rebalances the others."}</p>
                </div>
                <div
                    class="flex flex-wrap gap-1.5"
                    aria-label="Distribution presets"
                >
                    {for PRESETS.into_iter().map(|(name, weights)| {
                        let on_preset = props.on_preset.clone();
                        let onclick = Callback::from(move |_: MouseEvent| on_preset.emit(weights));
                        let selected = props.weights == weights;
                        html! {
                            <Segment
                                key={name}
                                on_select={onclick}
                                selected={selected}
                                class={classes!(
                                    "rounded-lg", "border", "px-3", "py-1.5", "text-xs", "font-medium",
                                    "focus-visible:outline-2", "focus-visible:outline-accent",
                                    if selected { "border-accent bg-accent-soft text-ink" } else { "border-line text-muted hover:bg-raised hover:text-ink" },
                                )}
                            >
                                <>{name}</>
                            </Segment>
                        }
                    })}
                </div>
            </div>
            <div
                class="flex h-4 w-full overflow-hidden rounded-lg border border-line bg-raised"
                role="img"
                aria-label={format!("Recognition distribution by qualifying day: {:?} percent", props.weights)}
            >
                {for props.weights.iter().enumerate().map(|(index, weight)| html! {
                    <div
                        key={index}
                        style={format!("width: {}%; opacity: {}", weight, 0.35 + index as f64 * 0.095)}
                        class="min-w-0 border-r border-surface/50 bg-accent last:border-r-0"
                        title={format!("Day {}: {}%", index + 1, weight)}
                    />
                })}
            </div>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-4 xl:grid-cols-7">
                {for props.weights.iter().enumerate().map(|(index, weight)| {
                    let on_change = props.on_change.clone();
                    let onchange = Callback::from(move |value: u64| on_change.emit((index, value as usize)));
                    let input_id = format!("recognition-day-{}", index + 1);
                    html! {
                        <div
                            key={index}
                            class="p-1"
                        >
                            <label
                                for={input_id.clone()}
                                class="block text-xs font-medium text-muted"
                            >{format!("Day {}", index + 1)}</label>
                            <div class="mt-1 flex items-center gap-1">
                                <NumberField
                                    id={input_id}
                                    range={IntegerRange::new(0, 100, 1)}
                                    value={Some(u64::from(*weight))}
                                    normalize=true
                                    update={NumberUpdate::Commit(onchange)}
                                    class="w-full text-right text-sm font-semibold"
                                />
                                <span class={Typography::Caption.class()}>{"%"}</span>
                            </div>
                        </div>
                    }
                })}
            </div>
            <p class="text-right text-xs tabular-nums text-muted">
                {format!("Total: {}%", props.weights.iter().map(|value| usize::from(*value)).sum::<usize>())}
            </p>
        </section>
    }
}
