use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::Segment;

#[derive(Properties, PartialEq)]
pub struct TimeWeaverRoundLengthProps {
    pub selected_count: usize,
    pub on_select: Callback<usize>,
}

#[function_component(TimeWeaverRoundLength)]
pub fn time_weaver_round_length(props: &TimeWeaverRoundLengthProps) -> Html {
    html! {
        <fieldset
            class="space-y-2"
            data-component="time-weaver-round-length"
        >
            <legend class="mb-2 text-sm font-semibold text-ink">{"Round length"}</legend>
            <div
                class="grid grid-cols-3 gap-2"
                data-time-weaver-count-setting=""
            >
                {for [10_usize, 15, 20].into_iter().map(|count| {
                    let selected = props.selected_count == count;
                    let on_select = props.on_select.clone();
                    let on_click = Callback::from(move |_: MouseEvent| on_select.emit(count));
                    html! {
                        <Segment
                            key={count}
                            selected={selected}
                            on_select={on_click}
                            class={classes!(format!(
                                "rounded-xl border px-3 py-3 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action {}",
                                if selected {
                                    "border-accent bg-brand-action text-white"
                                } else {
                                    "border-line bg-raised text-ink hover:border-accent"
                                }
                            ))}
                            data={DataAttributes::default().with("data-action", "select-time-weaver-round-length").with("data-time-weaver-count", count.to_string())}
                        >
                            <>{format!("{count} prompts")}</>
                        </Segment>
                    }
                })}
            </div>
        </fieldset>
    }
}
