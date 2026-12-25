use chrono::{Duration, NaiveDate};
use std::rc::Rc;
use yew::prelude::*;
use zipeek_application::statistics::HistoryDayRow;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct HistoryCalendarProps {
    pub start: NaiveDate,
    pub rows: Rc<Vec<HistoryDayRow>>,
    pub selected_day: Option<String>,
    pub on_day: Callback<Option<NaiveDate>>,
}

#[function_component(HistoryCalendar)]
pub fn history_calendar(props: &HistoryCalendarProps) -> Html {
    let days = (0..7)
        .filter_map(|offset| props.start.checked_add_signed(Duration::days(offset)))
        .map(|date| {
            let key = date.format("%Y-%m-%d").to_string();
            let counts = props
                .rows
                .iter()
                .find(|row| row.day == key)
                .map(|row| [row.practice, row.games, row.study_sets])
                .unwrap_or_default();
            (date, key, counts)
        })
        .collect::<Vec<_>>();
    let max_count = days
        .iter()
        .map(|(_, _, counts)| counts.iter().map(|count| *count as u128).sum::<u128>())
        .max()
        .unwrap_or(0)
        .max(1);
    html! {
        <div
            class="mt-4 border-y border-line py-3"
            data-stats-history-calendar=""
        >
            <div
                class="grid grid-cols-7 gap-1"
                aria-label="Activity by saved local date"
            >
                {for days.into_iter().map(|(date, key, counts)| {
                    let selected = props.selected_day.as_deref() == Some(key.as_str());
                    let on_day = props.on_day.clone();
                    let onclick = Callback::from(move |_: MouseEvent| on_day.emit(if selected { None } else { Some(date) }));
                    let total = counts.iter().map(|count| *count as u128).sum::<u128>();
                    let label = format!("{}: {} Practice, {} Games, {} Study sets", key, counts[0], counts[1], counts[2]);
                    let class = classes!("flex", "min-w-0", "flex-col", "items-center", "gap-1", "rounded-lg", "border", "p-1", "text-xs", "focus-visible:outline-2", "focus-visible:outline-accent", if selected { classes!("border-accent", "bg-accent-soft") } else { classes!("border-transparent", "hover:bg-raised") });
                    html! {
                        <Button
                            class={class}
                            on_click={onclick}
                            title={label.clone()}
                            label={label}
                            pressed={selected.to_string()}
                            data={DataAttributes::default().with("data-stats-history-day", key)}
                        >
                            <span class="text-muted">{date.format("%a").to_string()}</span>
                            <span
                                class="flex h-12 w-3 flex-col-reverse justify-start overflow-hidden rounded-sm"
                                aria-hidden="true"
                            >
                                {for counts.into_iter().zip(["bg-brand-action", "bg-accent", "bg-muted"]).map(|(count, color)| {
                                    let height = count as u128 * 100 / max_count;
                                    let height = if count > 0 { height.max(1) } else { 0 };
                                    html! { <span class={color} style={format!("height: {height}%")} /> }
                                })}
                            </span>
                            <span class="font-medium tabular-nums">{date.format("%d").to_string()}</span>
                            <span class="text-muted tabular-nums">{total}</span>
                        </Button>
                    }
                })}
            </div>
            <div class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted">
                {for [("bg-brand-action", "Practice"), ("bg-accent", "Games"), ("bg-muted", "Study sets")].map(|(color, label)| html! {
                    <span class="inline-flex items-center gap-1.5"><span class={classes!("size-2.5", "rounded-sm", color)} aria-hidden="true" />{label}</span>
                })}
            </div>
        </div>
    }
}
