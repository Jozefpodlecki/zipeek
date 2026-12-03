use super::super::activity::{ActivityGrouping, ActivityTimeline};
use super::{CARD, CONTROL};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ActivityChartProps {
    pub timeline: ActivityTimeline,
}

#[function_component(ActivityChart)]
pub fn activity_chart(props: &ActivityChartProps) -> Html {
    let grouping = use_state(ActivityGrouping::default);
    let series = props.timeline.series(*grouping);
    html! { <section class={CARD} data-stats-activity-chart="">
        <div class="flex flex-wrap items-center justify-between gap-3"><div><h2 class="font-semibold">{"Activity over time"}</h2><p class="mt-1 text-xs text-muted">{"Practice sessions and games by recorded learner date"}</p></div>
            <div class="flex gap-1" aria-label="Activity grouping">{for ActivityGrouping::ALL.map(|value| {
                let selected = *grouping == value;
                let grouping = grouping.clone();
                let select = Callback::from(move |_: MouseEvent| grouping.set(value));
                html! { <button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{value.label()}</button> }
            })}</div>
        </div>
        if series.points.is_empty() { <p class="py-8 text-center text-sm text-muted">{"No recorded Practice sessions or games in this period."}</p> }
        <div class="mt-5 flex gap-3 overflow-x-auto pb-2" role="list" aria-label="Activity totals">
            {for series.points.iter().map(|point| {
                let totals = point.totals;
                let label = format!("{}: {} Practice sessions, {} games, {} correct of {} assessed attempts", point.label, totals.practice_sessions, totals.game_sessions, totals.correct_attempts, totals.assessed_attempts);
                html! { <div key={point.label.clone()} class="min-w-16 flex-1 text-center" role="listitem" aria-label={label.clone()} title={label}>
                    <p class="mb-2 text-xs tabular-nums text-ink">{point.sessions}</p>
                    <div class="flex h-32 items-end rounded-lg bg-raised"><div class="flex w-full flex-col justify-end overflow-hidden rounded-t-md bg-accent/35" style={format!("height:{}%", point.bar_height_percent)}><div class="w-full bg-accent" style={format!("height:{}%", point.practice_share_percent)} /></div></div>
                    <p class="mt-2 whitespace-nowrap text-xs text-muted">{&point.label}</p>
                </div> }
            })}
        </div>
        <p class="mt-3 text-xs text-muted">{"Solid: Practice. Light: games. Correctness covers assessed attempts only."}</p>
        <details class="mt-3 text-sm"><summary class="cursor-pointer text-muted">{"View activity values"}</summary><div class="mt-3 overflow-x-auto"><table class="w-full text-left text-xs"><caption class="sr-only">{"Activity counts by reporting interval"}</caption><thead><tr><th scope="col" class="py-2">{"Date"}</th><th scope="col">{"Practice"}</th><th scope="col">{"Games"}</th><th scope="col">{"Correct / assessed"}</th></tr></thead><tbody>{for series.points.iter().map(|point| html!{<tr key={point.label.clone()} class="border-t border-line"><th scope="row" class="py-2 font-normal">{&point.label}</th><td>{point.totals.practice_sessions}</td><td>{point.totals.game_sessions}</td><td>{if point.totals.assessed_attempts == 0 { "Unassessed".into() } else { format!("{} / {}",point.totals.correct_attempts,point.totals.assessed_attempts) }}</td></tr>})}</tbody></table></div></details>
    </section> }
}

#[derive(Properties, PartialEq)]
pub struct RecognitionSummaryProps {
    pub distribution: super::super::recognition::RecognitionDistribution,
}

#[function_component(RecognitionSummary)]
pub fn recognition_summary(props: &RecognitionSummaryProps) -> Html {
    html! { <section class={CARD}>
        <h2 class="font-semibold">{"Recognition stages"}</h2><p class="mt-1 text-xs text-muted">{"Lifetime qualifying evidence. Recognition is separate from full proficiency."}</p>
        <div class="mt-4 grid gap-5 sm:grid-cols-2">{for [&props.distribution.vocabulary, &props.distribution.hanzi].map(|subject| html! {
            <div><div class="flex justify-between gap-3 text-sm"><h3 class="font-medium">{subject.label}</h3><span class="text-muted">{format!("{} items",subject.total)}</span></div>
                <div class="mt-3 grid grid-cols-8 gap-1">{for subject.stages.iter().map(|stage| {
                    let label = match stage.stage { 0 => "No active streak".into(), 7 => "Recognized".into(), value => format!("Stage {value}") };
                    html! { <div class="text-center" title={format!("{label}: {} items",stage.items)}><span class="text-xs tabular-nums">{stage.items}</span><div class="mt-1 flex h-16 items-end rounded bg-raised"><div class="w-full rounded-t bg-accent/75" style={format!("height:{}%",stage.height_percent)} /></div><span class="mt-1 block text-xs text-muted">{stage.stage}</span><span class="sr-only">{label}</span></div> }
                })}</div>
            </div>
        })}</div>
        <details class="mt-4 text-xs text-muted"><summary class="cursor-pointer">{"How recognition is earned"}</summary><p class="mt-2">{"Ten independent successes across at least three sessions per qualifying day, capped at four credits per session. Stage zero has no active streak; stage seven is recognized."}</p></details>
    </section> }
}
