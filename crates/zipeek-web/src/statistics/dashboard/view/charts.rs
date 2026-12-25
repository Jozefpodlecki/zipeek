use super::*;
use yew::prelude::*;
use zipeek_application::statistics::RecognitionDistribution;
use zipeek_application::statistics::*;
use zipeek_ui::display::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::layout::SectionHeader;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ActivityChartProps {
    pub timeline: ActivityTimeline,
}

#[function_component(ActivityChart)]
pub fn activity_chart(props: &ActivityChartProps) -> Html {
    let initial = if props.timeline.daily.points.len() > 90 {
        ActivityGrouping::Monthly
    } else if props.timeline.daily.points.len() > 30 {
        ActivityGrouping::Weekly
    } else {
        ActivityGrouping::Daily
    };
    let grouping = use_state(move || initial);
    let series = props.timeline.series(*grouping);
    html! { <section class={CARD} data-stats-activity-chart="">
        <SectionHeader
            title="Activity over time"
            description="Practice sessions and games by recorded learner date"
        >
            <div
                class="flex gap-1"
                aria-label="Activity grouping"
            >{for ActivityGrouping::ALL.map(|value| {
                let selected = *grouping == value;
                let grouping = grouping.clone();
                let select = Callback::from(move |_: MouseEvent| grouping.set(value));
                html! {
                    <Segment
                        class={CONTROL}
                        selected={selected}
                        on_select={select}
                    >
                        <>
                            {value.label()}
                        </>
                    </Segment>
                }
            })}</div>
        </SectionHeader>
        if series.points.is_empty() { <p class="py-8 text-center text-sm text-muted">{"No recorded Practice sessions or games in this period."}</p> }
        if !series.points.is_empty() {
            <svg
                viewBox={format!("0 0 {} 100", series.points.len())}
                preserveAspectRatio="none"
                class="mt-5 block h-32 w-full text-accent"
                role="img"
                aria-label="Recorded Practice and game sessions by interval; exact values below"
            >
                {for series.points.iter().enumerate().map(|(index, point)| {
                    let totals = point.totals;
                    let label = format!("{}: {} Practice sessions, {} games, {} correct of {} assessed attempts", point.label, totals.practice_sessions, totals.game_sessions, totals.correct_attempts, totals.assessed_attempts);
                    let height = f64::from(point.bar_height_percent);
                    let practice = height * f64::from(point.practice_share_percent) / 100.0;
                    let games = height - practice;
                    let x = (index as f64 + 0.1).to_string();
                    html! { <g key={point.label.clone()}><title>{label}</title>
                        <rect
                            x={x.clone()}
                            y="0"
                            width="0.8"
                            height="100"
                            class="fill-raised"
                        />
                        <rect
                            x={x.clone()}
                            y={(100.0-height).to_string()}
                            width="0.8"
                            height={games.to_string()}
                            fill="currentColor"
                            fill-opacity=".35"
                        />
                        <rect
                            x={x}
                            y={(100.0-practice).to_string()}
                            width="0.8"
                            height={practice.to_string()}
                            fill="currentColor"
                        />
                    </g> }
                })}
            </svg>
        }
        <div class="mt-2 flex justify-between gap-2 text-xs text-muted">
            <span>
                {series.points.first().map(|point| point.label.as_str()).unwrap_or_default()}
            </span>
            <span>
                {series.points.last().map(|point| point.label.as_str()).unwrap_or_default()}
            </span>
        </div>
        <div class="mt-3 flex flex-wrap gap-4 text-xs text-muted">
            <span class="flex items-center gap-1.5">
                <span class="size-2 rounded-sm bg-accent"/>
                {"Practice"}
            </span>
            <span class="flex items-center gap-1.5">
                <span class="size-2 rounded-sm bg-accent/35"/>
                {"Games"}
            </span>
        </div>
        <DisclosurePanel
            class="mt-3 text-sm"
            summary_class="cursor-theme-pointer text-muted"
            summary={html! {{"View activity values"}}}
        ><div class="mt-3 overflow-x-auto"><DataTable style={TableStyle::Compact}><caption class="sr-only">{"Activity counts by reporting interval"}</caption><thead><tr><th scope="col" class="py-2">{"Date"}</th><th scope="col">{"Practice"}</th><th scope="col">{"Games"}</th><th scope="col">{"Correct / assessed"}</th></tr></thead><tbody>{for series.points.iter().map(|point| html!{
            <tr
                key={point.label.clone()}
                class="border-t border-line"
            >
                <th
                    scope="row"
                    class="py-2 font-normal"
                >
                    {&point.label}
                </th>
                <td>
                    {point.totals.practice_sessions}
                </td>
                <td>
                    {point.totals.game_sessions}
                </td>
                <td>
                    {if point.totals.assessed_attempts == 0 { "Unassessed".into() } else { format!("{} / {}",point.totals.correct_attempts,point.totals.assessed_attempts) }}
                </td>
            </tr>
        })}</tbody></DataTable></div></DisclosurePanel>
    </section> }
}

#[derive(Properties, PartialEq)]
pub struct RecognitionSummaryProps {
    pub distribution: RecognitionDistribution,
}

#[function_component(RecognitionSummary)]
pub fn recognition_summary(props: &RecognitionSummaryProps) -> Html {
    html! { <section class={CARD}>
        <h2 class={Typography::Heading.class()}>
            {"Recognition stages"}
        </h2>
        <p class="mt-1 text-xs text-muted">
            {"Lifetime qualifying evidence. Recognition is separate from full proficiency."}
        </p>
        <div class="mt-4 grid gap-5">{for [&props.distribution.vocabulary, &props.distribution.hanzi].map(|subject| html! {
            <div><div class="flex justify-between gap-3 text-sm"><h3 class="font-medium">{subject.label}</h3><span class="text-muted">{format!("{} items",subject.total)}</span></div>
                <div class="mt-3 grid grid-cols-8 gap-1.5">{for subject.stages.iter().map(|stage| {
                    let label = match stage.stage { 0 => "No active streak".into(), 7 => "Recognized".into(), value => format!("Stage {value}") };
                    html! {
                        <div
                            class="text-center"
                            title={format!("{label}: {} items",stage.items)}
                        >
                            <span class="block h-4 text-xs tabular-nums">
                                {if stage.items == 0 { String::new() } else { stage.items.to_string() }}
                            </span>
                            <div class="mt-1 flex h-12 items-end rounded bg-raised">
                                <div
                                    class="w-full rounded-t bg-accent/75"
                                    style={format!("height:{}%",stage.height_percent)}
                                />
                            </div>
                            <span class="mt-1 block text-xs text-muted">
                                {stage.stage}
                            </span>
                            <span class="sr-only">
                                {format!("{label}: {} items", stage.items)}
                            </span>
                        </div>
                    }
                })}</div>
            </div>
        })}</div>
        <DisclosurePanel
            class="mt-4 text-xs text-muted"
            summary_class="cursor-theme-pointer"
            summary={html! {{"How recognition is earned"}}}
        >
            <p class="mt-2">
                {"Each item earns at most one qualifying success per completed session. Required days, daily successes and minimum sessions follow the recognition policy captured at session launch."}
            </p>
        </DisclosurePanel>
    </section> }
}
