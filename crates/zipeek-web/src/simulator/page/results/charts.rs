use crate::appearance::*;
use crate::platform::browser::use_browser_window;
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use std::cell::{Cell, RefCell};
use std::{collections::BTreeMap, rc::Rc};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::charts::ChartInstance;
use zipeek_simulator::*;
use zipeek_ui::typography::Typography;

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
        <section
            class="rounded-xl border border-line bg-surface p-4"
            data-simulator-stage-chart={props.label.clone()}
        >
            <div class="flex items-center justify-between gap-2">
                <h5 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                    <Icon
                        data={IconData::LUCIDE_GRADUATION_CAP}
                        width="16px"
                        height="16px"
                    />
                    {&props.label}
                </h5>
                <span class="text-xs tabular-nums text-muted">
                    {format!("{total} items")}
                </span>
            </div>
            <div class="mt-3 grid grid-cols-7 gap-2">
                {for props.counts.iter().enumerate().map(|(index, count)| {
                    let height = 100.0 * *count as f64 / maximum as f64;
                    html! {
                        <div
                            key={index}
                            class="min-w-0 text-center"
                            title={format!("Day {}: {} items", index + 1, count)}
                        >
                            <span class="text-xs font-semibold tabular-nums text-ink">
                                {count}
                            </span>
                            <div class="mt-1 flex h-20 items-end overflow-hidden rounded bg-raised">
                                <div
                                    class="w-full rounded-t bg-accent/80 transition-[height] duration-200 motion-reduce:transition-none"
                                    style={format!("height: {height:.2}%")}
                                />
                            </div>
                            <span class="mt-1 block text-xs text-muted">
                                {format!("D{}", index + 1)}
                            </span>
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
        <section
            class="rounded-xl border border-line bg-surface p-4"
            data-simulator-activity-timeline=""
        >
            <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                <Icon
                    data={IconData::LUCIDE_ACTIVITY}
                    width="16px"
                    height="16px"
                />
                {"Activity over time"}
            </h4>
            <div
                class="mt-3 grid gap-2"
                style={format!("grid-template-columns: repeat({}, minmax(0, 1fr))", months.len().max(1))}
            >
                {for months.iter().map(|(month, (practice, games))| {
                    let total = *practice + *games;
                    let height = 100.0 * total as f64 / highest as f64;
                    let game_share = if total == 0 { 0.0 } else { 100.0 * *games as f64 / total as f64 };
                    html! {
                        <div
                            key={month.clone()}
                            class="min-w-0 text-center"
                            title={format!("{}: {} practice sessions, {} games", month, practice, games)}
                        >
                            <span class="text-xs font-semibold tabular-nums text-ink">
                                {total}
                            </span>
                            <div class="mt-1 flex h-24 items-end rounded bg-raised">
                                <div
                                    class="flex w-full flex-col justify-end overflow-hidden rounded-t bg-accent/70"
                                    style={format!("height: {height:.2}%")}
                                >
                                    <div
                                        class="w-full bg-accent"
                                        style={format!("height: {game_share:.2}%")}
                                    />
                                </div>
                            </div>
                            <span class="mt-1 block truncate text-xs text-muted">
                                {month}
                            </span>
                        </div>
                    }
                })}
            </div>
            <p class="mt-2 text-xs text-muted">
                {"Practice and game sessions per calendar month (UTC)."}
            </p>
        </section>
    }
}

#[function_component(DailyActivityChart)]
pub fn daily_activity_chart(props: &ActivityTimelineProps) -> Html {
    let canvas = use_node_ref();
    let window = use_browser_window();
    let preset = use_appearance().preset;
    let theme = use_theme();
    let unavailable = use_state(|| false);
    {
        let canvas = canvas.clone();
        let unavailable = unavailable.clone();
        use_effect_with(
            (props.scenario.clone(), preset, theme),
            move |(scenario, _, _)| {
                let active = Rc::new(Cell::new(true));
                let instance = Rc::new(RefCell::new(None::<ChartInstance>));
                if let Some(canvas) = canvas.cast::<HtmlCanvasElement>() {
                    let mut counts = BTreeMap::<String, (usize, usize)>::new();
                    for session in &scenario.sessions {
                        let day = session.completed_at.format("%Y-%m-%d").to_string();
                        let count = counts.entry(day).or_default();
                        match &session.activity {
                            SimulatedActivity::Practice(_) => count.0 += 1,
                            SimulatedActivity::Game(_) => count.1 += 1,
                        }
                    }
                    let style = window.get_computed_style(&canvas).ok().flatten();
                    let token = |name: &str| {
                        style
                            .as_ref()
                            .and_then(|style| style.get_property_value(name).ok())
                            .unwrap_or_default()
                            .trim()
                            .to_owned()
                    };
                    let accent = token("--accent");
                    let secondary = token("--text-secondary");
                    let muted = token("--muted");
                    let border = token("--border");
                    let config = serde_json::json!({
                        "type": "bar",
                        "data": {
                            "labels": counts.keys().collect::<Vec<_>>(),
                            "datasets": [
                                {"label": "Practice", "data": counts.values().map(|count| count.0).collect::<Vec<_>>(), "backgroundColor": accent},
                                {"label": "Games", "data": counts.values().map(|count| count.1).collect::<Vec<_>>(), "backgroundColor": secondary}
                            ]
                        },
                        "options": {
                            "responsive": true, "maintainAspectRatio": false, "animation": false,
                            "plugins": {"legend": {"labels": {"color": muted}}},
                            "scales": {"x": {"stacked": true, "ticks": {"color": muted}, "grid": {"color": border}}, "y": {"stacked": true, "beginAtZero": true, "ticks": {"precision": 0, "color": muted}, "grid": {"color": border}}}
                        }
                    });
                    let active = active.clone();
                    let instance = instance.clone();
                    unavailable.set(false);
                    spawn_local(async move {
                        let result = match config.serialize(&Serializer::json_compatible()) {
                            Ok(config) => ChartInstance::create(&canvas, &config).await,
                            Err(error) => Err(JsValue::from_str(&error.to_string())),
                        };
                        if active.get() {
                            match result {
                                Ok(chart) => *instance.borrow_mut() = Some(chart),
                                Err(error) => {
                                    log::warn!(
                                        "Simulator daily activity chart unavailable: {error:?}"
                                    );
                                    unavailable.set(true);
                                }
                            }
                        }
                    });
                }
                move || {
                    active.set(false);
                    instance.borrow_mut().take();
                }
            },
        );
    }
    html! {
        <section
            class="space-y-2 rounded-xl border border-line bg-surface p-4"
            data-simulator-daily-chart=""
        >
            <h4 class="font-semibold text-ink">{"Daily generated activity (UTC)"}</h4>
            <div class={classes!("relative", "h-64", if *unavailable { Some("hidden") } else { None })}>
                <canvas
                    ref={canvas}
                    role="img"
                    aria-label="Stacked bars of generated Practice and game sessions on active days"
                />
            </div>
            if *unavailable {
                <p class={Typography::Caption.class()}>
                    {"Chart unavailable. Monthly activity and the generated session list remain available below."}
                </p>
            }
            <p class={Typography::Caption.class()}>
                {"Days with generated activity only; counts are generated, not committed."}
            </p>
        </section>
    }
}
