use crate::simulator::task::SimulatorTaskState;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ActivityBreakdownProps {
    pub task: SimulatorTaskState,
    pub games: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutcomeSort {
    Attempts,
    Accuracy,
    Name,
}

#[function_component(ActivityBreakdown)]
pub fn activity_breakdown(props: &ActivityBreakdownProps) -> Html {
    let sort = use_state_eq(|| OutcomeSort::Attempts);
    let Some(report) = &props.task.report else {
        return Html::default();
    };
    let mut counts = if props.games {
        report.games.clone()
    } else {
        report.exercises.clone()
    };
    counts.sort_by(|a, b| {
        let order = match *sort {
            OutcomeSort::Attempts => b.total.cmp(&a.total),
            OutcomeSort::Accuracy => b.accuracy().total_cmp(&a.accuracy()),
            OutcomeSort::Name => a.label.cmp(&b.label),
        };
        order.then_with(|| a.label.cmp(&b.label))
    });
    let unit = if props.games { "Rounds" } else { "Attempts" };
    let sort_button = |label: &'static str, value: OutcomeSort| {
        let selected = *sort == value;
        let sort = sort.clone();
        let onclick = Callback::from(move |_: MouseEvent| sort.set(value));
        html! {
            <Button
                on_click={onclick}
                pressed={selected.to_string()}
                title={format!("Sort by {label}")}
                class={classes!("inline-flex", "items-center", "gap-1", "focus-visible:outline-2", "focus-visible:outline-accent", if selected { "text-accent" } else { "text-muted" })}
            >
                {label}
                if selected { <Icon data={if value == OutcomeSort::Name { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_CHEVRON_DOWN }} width="12px" height="12px" /> }
            </Button>
        }
    };
    html! {
        if counts.is_empty() {
            <p class={Typography::BodyMuted.class()}>{"No generated outcomes."}</p>
        } else {
            <div class="overflow-x-auto">
                <table
                    class="w-full text-left text-sm"
                    data-simulator-outcomes=""
                >
                    <caption class="sr-only">
                        {if props.games { "Generated game outcomes" } else { "Generated exercise outcomes" }}
                    </caption>
                    <thead><tr class="text-xs text-muted">
                        <th
                            scope="col"
                            class="py-2"
                        >
                            {sort_button(if props.games { "Game" } else { "Exercise" }, OutcomeSort::Name)}
                        </th>
                        <th
                            scope="col"
                            class="px-2 text-right"
                        >
                            {sort_button(unit, OutcomeSort::Attempts)}
                        </th>
                        <th
                            scope="col"
                            class="px-2 text-right"
                        >{"Correct"}</th>
                        <th
                            scope="col"
                            class="min-w-24 pl-3 text-right"
                        >
                            {sort_button("Accuracy", OutcomeSort::Accuracy)}
                        </th>
                    </tr></thead>
                    <tbody>{for counts.iter().map(|row| {
                        let accuracy = row.accuracy() * 100.0;
                        html! {
                            <tr
                                key={row.label.clone()}
                                class="border-t border-line"
                            >
                                <th
                                    scope="row"
                                    class="py-3 font-normal"
                                >{&row.label}</th>
                                <td class="px-2 text-right tabular-nums">{row.total}</td>
                                <td class="px-2 text-right tabular-nums">
                                    {row.correct}
                                </td>
                                <td class="pl-3 text-right">
                                    <span class="text-xs tabular-nums">
                                        {format!("{accuracy:.1}%")}
                                    </span>
                                    <div
                                        class="mt-1 h-1.5 overflow-hidden rounded-full bg-raised"
                                        aria-hidden="true"
                                    >
                                        <div
                                            class="h-full bg-accent"
                                            style={format!("width: {accuracy:.2}%")}
                                        />
                                    </div>
                                </td>
                            </tr>
                        }
                    })}</tbody>
                </table>
            </div>
        }
    }
}
