use zipeek_ui::display::DataTable;
use zipeek_ui::typography::Typography;
mod calendar;
mod detail_loader;
mod details;

use super::loader::CalendarLoadState;
use super::*;
use calendar::HistoryCalendar;
use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use detail_loader::use_history_detail;
use details::HistoryDetails;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::statistics::*;
use zipeek_db::learning::history_summary::*;
use zipeek_pedagogy::learning::RecordingSource;
use zipeek_pedagogy::learning::games::Game;
use zipeek_ui::button::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum HistoryView {
    #[default]
    Timeline,
    Table,
}

#[derive(Properties, PartialEq)]
pub struct HistoryExplorerProps {
    pub data: Rc<SectionPayload>,
    pub view: HistoryView,
    pub on_view: Callback<HistoryView>,
    pub week_start: Option<NaiveDate>,
    pub selected_day: Option<String>,
    pub on_day: Callback<Option<NaiveDate>>,
    pub calendar: CalendarLoadState,
    pub revision: u64,
    pub refresh: u64,
    pub busy: bool,
}

#[function_component(HistoryExplorer)]
pub fn history_explorer(props: &HistoryExplorerProps) -> Html {
    let inspected = use_state_eq(|| None::<String>);
    let on_inspect = {
        let inspected = inspected.clone();
        Callback::from(move |id: String| {
            inspected.set(if inspected.as_deref() == Some(id.as_str()) {
                None
            } else {
                Some(id)
            });
        })
    };
    let selected = inspected.as_deref();
    let entries = &props.data.history;
    let selected_entry = if props.busy {
        None
    } else {
        entries
            .iter()
            .find(|entry| selected == Some(entry.id.as_str()))
            .cloned()
    };
    let detail = use_history_detail(selected_entry, props.revision, props.refresh);
    html! {
        <section
            class={CARD}
            data-stats-history=""
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class={Typography::Heading.class()}>
                    {"Learning history"}
                </h2>
                <div
                    class="flex gap-1"
                    aria-label="History presentation"
                >
                    {for [(HistoryView::Timeline, "Timeline", IconData::LUCIDE_LIST), (HistoryView::Table, "Table", IconData::LUCIDE_TABLE)].map(|(view, label, icon)| {
                        let selected = props.view == view;
                        let on_view = props.on_view.clone();
                        let onclick = Callback::from(move |_: MouseEvent| on_view.emit(view));
                        let class = classes!(CONTROL, if selected { "border-accent" } else { "border-line" });
                        html! {
                            <IconButton
                                class={class}
                                on_click={onclick}
                                title={label}
                                label={label}
                                pressed={selected.to_string()}
                                icon={icon}
                                width="18px"
                                height="18px"
                            />
                        }
                    })}
                </div>
            </div>
            if let Some(start) = props.week_start {
                {match &props.calendar {
                    CalendarLoadState::Ready(rows) => html! {
                        <HistoryCalendar
                            {start}
                            rows={rows.clone()}
                            selected_day={props.selected_day.clone()}
                            on_day={props.on_day.clone()}
                        />
                    },
                    CalendarLoadState::Loading => html! {
                        <p
                            class="min-h-24 py-3 text-xs text-muted"
                            role="status"
                        >
                            {"Loading activity calendar…"}
                        </p>
                    },
                    CalendarLoadState::Failed(error) => html! {
                        <p
                            class="py-3 text-xs text-muted"
                            role="alert"
                        >
                            {format!("Calendar unavailable: {error}")}
                        </p>
                    },
                }}
            }
            if entries.is_empty() {
                <p
                    class="py-8 text-center text-sm text-muted"
                    role="status"
                    data-stats-history-view={if props.view == HistoryView::Timeline { "timeline" } else { "table" }}
                >
                    {"No recorded activities match these filters."}
                </p>
            } else if props.view == HistoryView::Timeline {
                <div
                    class="mt-4 divide-y divide-line"
                    data-stats-history-view="timeline"
                >
                    {for entries.iter().enumerate().map(|(index, entry)| {
                        let open = !props.busy && selected == Some(entry.id.as_str());
                        let show_date = index == 0 || entries[index - 1].local_day != entry.local_day;
                        let onclick = inspect_callback(&on_inspect, entry);
                        html! {
                            <article
                                key={entry.id.clone()}
                                class="py-3"
                                data-stats-session-id={entry.id.clone()}
                            >
                                if show_date {
                                    <p class="mb-3 text-xs font-semibold text-muted">
                                        {&entry.local_day}
                                    </p>
                                }
                                <Button
                                    on_click={onclick}
                                    disabled={props.busy}
                                    expanded={open.to_string()}
                                    class="flex w-full items-center gap-3 rounded-lg text-left focus-visible:outline-2 focus-visible:outline-accent"
                                >
                                    <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-raised text-ink">
                                        <Icon
                                            data={activity_icon(entry)}
                                            width="20px"
                                            height="20px"
                                        />
                                    </span>
                                    <span class="min-w-0 flex-1">
                                        <span class="block font-medium text-sm">
                                            {entry_title(entry)}
                                        </span>
                                        <span class="mt-1 block text-xs text-muted">
                                            {timestamp(entry)}
                                        </span>
                                        <span class="mt-1 block text-xs">
                                            {entry_summary(entry)}
                                        </span>
                                    </span>
                                    {origin(entry.source)}
                                    <Icon
                                        data={if open { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_CHEVRON_DOWN }}
                                        width="18px"
                                        height="18px"
                                    />
                                </Button>
                                if open {
                                    <HistoryDetails
                                        key={entry.id.clone()}
                                        entry={entry.clone()}
                                        detail={detail.clone()}
                                    />
                                }
                            </article>
                        }
                    })}
                </div>
            } else {
                <div
                    class="mt-4 overflow-x-auto"
                    data-stats-history-view="table"
                >
                    <DataTable class="w-full min-w-[34rem] text-left text-sm">
                        <caption class="sr-only">
                            {"Recorded learning events"}
                        </caption>
                        <thead class="text-xs text-muted">
                            <tr>
                                <th
                                    scope="col"
                                    class="pb-2 pr-3"
                                >
                                    {"Date and time"}
                                </th>
                                <th
                                    scope="col"
                                    class="pb-2 pr-3"
                                >
                                    {"Activity"}
                                </th>
                                <th
                                    scope="col"
                                    class="pb-2 pr-3"
                                >
                                    {"Source"}
                                </th>
                                <th
                                    scope="col"
                                    class="pb-2 text-right"
                                >
                                    <span class="sr-only">
                                        {"Inspect"}
                                    </span>
                                </th>
                            </tr>
                        </thead>
                        {for entries.iter().map(|entry| {
                            let open = !props.busy && selected == Some(entry.id.as_str());
                            let onclick = inspect_callback(&on_inspect, entry);
                            html! {
                                <tbody
                                    key={entry.id.clone()}
                                    data-stats-session-id={entry.id.clone()}
                                    class="border-t border-line"
                                >
                                    <tr>
                                        <td class="py-3 pr-3 text-xs text-muted">
                                            {timestamp(entry)}
                                        </td>
                                        <th
                                            scope="row"
                                            class="py-3 pr-3 font-medium"
                                        >
                                            <span class="inline-flex items-center gap-2">
                                                <Icon
                                                    data={activity_icon(entry)}
                                                    width="17px"
                                                    height="17px"
                                                />
                                                {entry_title(entry)}
                                            </span>
                                            <span class="mt-1 block font-normal text-xs text-muted">
                                                {entry_summary(entry)}
                                            </span>
                                        </th>
                                        <td class="py-3 pr-3">
                                            {origin(entry.source)}
                                        </td>
                                        <td class="py-3 text-right">
                                            <IconButton
                                                class={CONTROL}
                                                on_click={onclick}
                                                disabled={props.busy}
                                                expanded={open.to_string()}
                                                label={format!("Inspect {}", entry_title(entry))}
                                                title="Inspect activity"
                                                icon={if open { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_CHEVRON_DOWN }}
                                                width="18px"
                                                height="18px"
                                            />
                                        </td>
                                    </tr>
                                    if open {
                                        <tr>
                                            <td colspan="4">
                                                <HistoryDetails
                                                    key={entry.id.clone()}
                                                    entry={entry.clone()}
                                                    detail={detail.clone()}
                                                />
                                            </td>
                                        </tr>
                                    }
                                </tbody>
                            }
                        })}
                    </DataTable>
                </div>
            }
        </section>
    }
}

fn inspect_callback(callback: &Callback<String>, entry: &HistoryEntry) -> Callback<MouseEvent> {
    let callback = callback.clone();
    let id = entry.id.clone();
    Callback::from(move |_| callback.emit(id.clone()))
}

fn entry_title(entry: &HistoryEntry) -> String {
    let Ok(summary) = &entry.summary else {
        return "Unreadable activity".into();
    };
    match &summary.activity {
        HistoryActivitySummary::Practice {
            incremental: true, ..
        } => "Practice round".into(),
        HistoryActivitySummary::Practice { .. } => "Practice".into(),
        HistoryActivitySummary::Game { game, .. } => game.title().into(),
        HistoryActivitySummary::StudySet { title, .. } => title.clone(),
    }
}

fn activity_icon(entry: &HistoryEntry) -> IconData {
    match entry.summary.as_ref().map(|summary| &summary.activity) {
        Ok(HistoryActivitySummary::Practice { .. }) => IconData::LUCIDE_BOOK_OPEN,
        Ok(HistoryActivitySummary::Game { .. }) => IconData::LUCIDE_GAMEPAD_2,
        Ok(HistoryActivitySummary::StudySet { .. }) => IconData::LUCIDE_LAYERS,
        Err(_) => IconData::LUCIDE_ALERT_TRIANGLE,
    }
}

fn timestamp(entry: &HistoryEntry) -> String {
    let Some(utc) = DateTime::<Utc>::from_timestamp_millis(entry.cursor_ms) else {
        return "Invalid timestamp".into();
    };
    if let Ok(summary) = &entry.summary {
        let time = &summary.completed_at;
        if let Some(offset) = FixedOffset::east_opt(time.offset_minutes * 60) {
            return format!(
                "{} · {}",
                utc.with_timezone(&offset).format("%d %b %Y %H:%M %:z"),
                time.timezone_iana
            );
        }
    }
    utc.format("%d %b %Y %H:%M UTC").to_string()
}

fn origin(source: RecordingSource) -> Html {
    let (label, title) = match source {
        RecordingSource::Learner => ("Learner", "Recorded learner activity"),
        RecordingSource::Simulator => ("Simulated", "Synthetic simulator evidence"),
    };
    html! { <span class="shrink-0 rounded-md border border-line px-2 py-1 text-xs text-muted" data-history-origin={if source == RecordingSource::Simulator { "simulator" } else { "learner" }} {title}>{label}</span> }
}

fn entry_summary(entry: &HistoryEntry) -> String {
    let Ok(summary) = &entry.summary else {
        return "Saved activity summary could not be read".into();
    };
    let outcome = match &summary.activity {
        HistoryActivitySummary::Practice { attempts: 1, .. } => "1 attempt".into(),
        HistoryActivitySummary::Practice { attempts, .. } => format!("{attempts} attempts"),
        HistoryActivitySummary::StudySet { items, .. } => format!("{items} items acquired"),
        HistoryActivitySummary::Game {
            game,
            rounds,
            correct,
            details,
        } => match details {
            GameListDetails::IconPairs {
                matched,
                assisted,
                failed,
            } => {
                format!("{matched} matched · {assisted} assisted · {failed} failed")
            }
            GameListDetails::CloudMatch {
                matched_pairs,
                score,
                mistakes,
            } => {
                format!("{matched_pairs} matched · {score} points · {mistakes} mistakes")
            }
            GameListDetails::Crosswords {
                filled_cells,
                total_cells,
                mistakes,
            } => {
                format!("{filled_cells}/{total_cells} cells · {mistakes} mistakes")
            }
            GameListDetails::Mistakes { mistakes } => {
                format!("{rounds} items · {mistakes} mistakes")
            }
            GameListDetails::Aggregate => {
                let label = if *game == Game::IconPairs {
                    "pairs matched"
                } else {
                    "correct"
                };
                format!("{correct} / {rounds} {label}")
            }
        },
    };
    match summary.elapsed_seconds {
        Some(seconds) if seconds < 60 => format!("{outcome} · {seconds}s"),
        Some(seconds) => format!("{outcome} · {}m {:02}s", seconds / 60, seconds % 60),
        None => outcome,
    }
}
