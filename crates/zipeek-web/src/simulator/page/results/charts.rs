use crate::simulator::engine::{Scenario, SimulatedActivity};
use std::{collections::BTreeMap, rc::Rc};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct StageChartProps {
    pub label: AttrValue,
    pub counts: [usize; 7],
}

#[function_component(StageChart)]
pub fn stage_chart(props: &StageChartProps) -> Html {
    let maximum = props.counts.iter().copied().max().unwrap_or(0).max(1);
    let total: usize = props.counts.iter().sum();
    html! {
        <section class="rounded-xl border border-line bg-surface p-4" data-simulator-stage-chart={props.label.clone()}>
            <div class="flex items-center justify-between gap-2">
                <h5 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                    <Icon data={IconData::LUCIDE_GRADUATION_CAP} width="16px" height="16px" />
                    {&props.label}
                </h5>
                <span class="text-xs tabular-nums text-muted">{format!("{total} items")}</span>
            </div>
            <div class="mt-3 grid grid-cols-7 gap-2">
                {for props.counts.iter().enumerate().map(|(index, count)| {
                    let height = 100.0 * *count as f64 / maximum as f64;
                    html! {
                        <div key={index} class="min-w-0 text-center" title={format!("Day {}: {} items", index + 1, count)}>
                            <span class="text-xs font-semibold tabular-nums text-ink">{count}</span>
                            <div class="mt-1 flex h-20 items-end overflow-hidden rounded bg-raised">
                                <div class="w-full rounded-t bg-accent/80 transition-[height] duration-200 motion-reduce:transition-none"
                                    style={format!("height: {height:.2}%")} />
                            </div>
                            <span class="mt-1 block text-xs text-muted">{format!("D{}", index + 1)}</span>
                        </div>
                    }
                })}
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct ActivityTimelineProps {
    pub scenario: Rc<Scenario>,
}

#[function_component(ActivityTimeline)]
pub fn activity_timeline(props: &ActivityTimelineProps) -> Html {
    let mut months: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for session in &props.scenario.sessions {
        let key = session.completed_at.format("%Y-%m").to_string();
        let count = months.entry(key).or_default();
        match &session.activity {
            SimulatedActivity::Practice(_) => count.0 += 1,
            SimulatedActivity::Game(_) => count.1 += 1,
        }
    }
    let highest = months
        .values()
        .map(|(practice, games)| *practice + *games)
        .max()
        .unwrap_or(0)
        .max(1);
    html! {
        <section class="rounded-xl border border-line bg-surface p-4" data-simulator-activity-timeline="">
            <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                <Icon data={IconData::LUCIDE_ACTIVITY} width="16px" height="16px" />
                {"Activity over time"}
            </h4>
            <div class="mt-3 grid gap-2" style={format!("grid-template-columns: repeat({}, minmax(0, 1fr))", months.len().max(1))}>
                {for months.iter().map(|(month, (practice, games))| {
                    let total = *practice + *games;
                    let height = 100.0 * total as f64 / highest as f64;
                    let game_share = if total == 0 { 0.0 } else { 100.0 * *games as f64 / total as f64 };
                    html! {
                        <div key={month.clone()} class="min-w-0 text-center" title={format!("{}: {} practice sessions, {} games", month, practice, games)}>
                            <span class="text-xs font-semibold tabular-nums text-ink">{total}</span>
                            <div class="mt-1 flex h-24 items-end rounded bg-raised">
                                <div class="flex w-full flex-col justify-end overflow-hidden rounded-t bg-accent/70"
                                    style={format!("height: {height:.2}%")}>
                                    <div class="w-full bg-accent" style={format!("height: {game_share:.2}%")} />
                                </div>
                            </div>
                            <span class="mt-1 block truncate text-xs text-muted">{month}</span>
                        </div>
                    }
                })}
            </div>
            <p class="mt-2 text-xs text-muted">{"Practice and game sessions per calendar month (UTC)."}</p>
        </section>
    }
}
