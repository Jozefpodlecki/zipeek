use chrono::{DateTime, Utc};
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_simulator::LearningSubject;
use zipeek_simulator::*;
use zipeek_ui::button::IconButton;
use zipeek_ui::display::*;
use zipeek_ui::typography::Typography;

use super::charts::*;

fn relative_time(then: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let elapsed = now.signed_duration_since(then);
    if elapsed.num_seconds() < 0 {
        return then.format("%d %b %Y").to_string();
    }
    let minutes = elapsed.num_minutes();
    if minutes < 1 {
        "Just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else if elapsed.num_hours() < 24 {
        format!("{} h ago", elapsed.num_hours())
    } else if elapsed.num_days() < 30 {
        format!("{} d ago", elapsed.num_days())
    } else {
        then.format("%d %b %Y").to_string()
    }
}

#[derive(Properties, PartialEq)]
pub struct HistoryReportProps {
    pub scenario: Option<Rc<Scenario>>,
}

#[function_component(HistoryReport)]
pub fn history_report(props: &HistoryReportProps) -> Html {
    let page = use_state_eq(|| 0usize);
    let Some(value) = props.scenario.as_ref() else {
        return html! {
            <p
                data-simulator-history-preview=""
                class={Typography::BodyMuted.class()}
            >
                {"No scenario has been generated for this run."}
            </p>
        };
    };
    let now = Utc::now();
    let practice_sessions = value.sessions.len().saturating_sub(value.game_visits);
    let page_count = value.sessions.len().div_ceil(12).max(1);
    let current = (*page).min(page_count - 1);
    let previous = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set(current.saturating_sub(1)))
    };
    let next = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set((current + 1).min(page_count - 1)))
    };
    html! {
        <div
            class="space-y-4"
            data-simulator-history=""
        >
            <section class="border-t border-line pt-3">
                <h4 class="text-sm font-semibold text-ink">{"Generated history"}</h4>
                <dl class="mt-3 grid grid-cols-2 gap-3 xl:grid-cols-4">
                    {for [
                        ("Practice sessions", practice_sessions),
                        ("Game completions", value.game_visits),
                        ("Recognition credits", value.correct_recognitions),
                        ("Incorrect attempts", value.failed_attempts),
                    ].into_iter().map(|(name, count)| html! {
                        <div
                            key={name}
                            class="py-1"
                        >
                            <dt class="text-xs text-muted">{name}</dt>
                            <dd class="mt-1 text-lg font-semibold tabular-nums text-ink">
                                {count}
                            </dd>
                        </div>
                    })}
                </dl>
                <div
                    class="mt-3 flex items-center gap-2 text-xs text-muted"
                    data-simulator-history-period=""
                >
                    <Icon
                        data={IconData::LUCIDE_CLOCK}
                        width="16px"
                        height="16px"
                    />
                    <span>
                        {format!("{} to {}", value.earliest.format("%d %b %Y"), value.latest.format("%d %b %Y"))}
                    </span>
                    <span>{"· UTC"}</span>
                </div>
            </section>
            if let Some(preview) = &value.knowledge_preview {
                <section
                    class="space-y-2 border-t border-line pt-3"
                    data-simulator-knowledge-preview=""
                >
                    <h4 class="text-sm font-semibold text-ink">
                        {"Synthetic Knowledge Points preview"}
                    </h4>
                    <p class={Typography::Caption.class()}>
                        {"Synthetic rehearsal only, not saved learner mastery. Vocabulary and Hanzi: recognition; grammar: application. Radicals are unscored."}
                    </p>
                    <div class="overflow-x-auto">
                        <DataTable style={TableStyle::Standard}>
                            <thead class="text-xs text-muted">
                                <tr>
                                    <th scope="col">
                                        {"Subject"}
                                    </th>
                                    <th scope="col">
                                        {"Successes / attempts"}
                                    </th>
                                    <th scope="col">
                                        {"Points"}
                                    </th>
                                    <th
                                        scope="col"
                                        title="Items with all required chunks in the simulated competency"
                                    >
                                        {"Full chunks"}
                                    </th>
                                    <th scope="col">
                                        {"Debt"}
                                    </th>
                                </tr>
                            </thead>
                            <tbody>{for preview.rows.iter().map(|row| {
                                let label = match row.subject {
                                    LearningSubject::Hanzi => "Hanzi recognition",
                                    LearningSubject::Vocabulary => "Vocabulary recognition",
                                    LearningSubject::Grammar => "Grammar application",
                                    LearningSubject::Radical => "Radical",
                                };
                                let points = row.points();
                                html! {<tr class="border-t border-line"><th scope="row" class="py-2 font-normal">{label}</th><td class="tabular-nums">{format!("{} / {}", row.successes, row.attempts)}</td><td class="tabular-nums">{format!("{points:.2}")}</td><td class="tabular-nums">{row.mastered_items()}</td><td class="tabular-nums">{row.debt_units}</td></tr>}
                            })}</tbody>
                        </DataTable>
                    </div>
                    {for preview.rows.iter().map(|row| {
                        let maximum = row.items_by_chunks.iter().copied().max().unwrap_or(1).max(1);
                        html! {
                            <div class="space-y-1 text-xs text-muted">
                                <p class="font-medium text-ink">
                                    {format!("{} · earned chunks", row.subject.label())}
                                </p>
                                <div
                                    class="grid gap-1"
                                    style={format!("grid-template-columns: repeat({}, minmax(0, 1fr))", row.items_by_chunks.len())}
                                >
                                    {for row.items_by_chunks.iter().enumerate().map(|(chunks, count)| html! {
                                        <div
                                            class="min-w-0 text-center"
                                            title={format!("{chunks} chunks: {count} items")}
                                        >
                                            <span class="block tabular-nums text-ink">
                                                {count}
                                            </span>
                                            <div class="mt-1 flex h-20 items-end overflow-hidden rounded-sm bg-raised">
                                                <div
                                                    class="w-full rounded-t-sm bg-accent/80"
                                                    style={format!("height: {:.2}%", 100.0 * *count as f64 / maximum as f64)}
                                                />
                                            </div>
                                            <span class="mt-1 block tabular-nums">
                                                {chunks}
                                            </span>
                                        </div>
                                    })}
                                </div>
                            </div>
                        }
                    })}
                </section>
            }
            <DailyActivityChart scenario={value.clone()} />
            <ActivityTimeline scenario={value.clone()} />
            <div
                class="grid gap-3 lg:grid-cols-2"
                data-simulator-recognition-stages=""
            >
                <StageChart
                    label="Hanzi recognition"
                    counts={value.stage_counts}
                />
                <StageChart
                    label="Vocabulary recognition"
                    counts={value.word_stage_counts}
                />
            </div>
            <section class="border-t border-line pt-3">
                <h4 class="inline-flex items-center gap-2 text-sm font-semibold text-ink">
                    <Icon
                        data={IconData::LUCIDE_HISTORY}
                        width="16px"
                        height="16px"
                    />
                    {"Generated sessions"}
                </h4>
                <ul class="mt-2 divide-y divide-line text-sm">
                    {for value.sessions.iter().rev().skip(current * 12).take(12).map(|session| {
                        let (icon, label) = match &session.activity {
                            SimulatedActivity::Practice(attempts) => (
                                IconData::LUCIDE_BOOK_OPEN,
                                format!("Practice · {} attempts", attempts.len()),
                            ),
                            SimulatedActivity::Game(result) => (
                                IconData::LUCIDE_GAMEPAD_2,
                                format!("{} · {}/{} rounds", result.game().title(), result.correct_rounds(), result.round_count()),
                            ),
                        };
                        let timestamp = session.completed_at.format("%Y-%m-%d %H:%M UTC").to_string();
                        let relative = relative_time(session.completed_at, now);
                        html! {
                            <li
                                class="flex flex-wrap items-center justify-between gap-2 py-2"
                                data-simulator-session=""
                            >
                                <span class="inline-flex items-center gap-2 text-ink">
                                    <Icon
                                        data={icon}
                                        width="16px"
                                        height="16px"
                                    />
                                    {label}
                                </span>
                                <time
                                    datetime={session.completed_at.to_rfc3339()}
                                    title={timestamp}
                                    data-simulator-session-timestamp={session.completed_at.to_rfc3339()}
                                    class="text-xs tabular-nums text-muted"
                                >{relative}</time>
                            </li>
                        }
                    })}
                </ul>
                <div class="mt-3 flex items-center justify-end gap-2">
                    <IconButton
                        label="Previous generated page"
                        title="Previous page"
                        on_click={previous}
                        disabled={current == 0}
                        class="grid size-10 place-items-center rounded-lg border border-line disabled:opacity-40"
                        icon={IconData::LUCIDE_CHEVRON_LEFT}
                        width="18px"
                        height="18px"
                    />
                    <span class="text-xs tabular-nums text-muted">
                        {format!("{} / {}", current + 1, page_count)}
                    </span>
                    <IconButton
                        label="Next generated page"
                        title="Next page"
                        on_click={next}
                        disabled={current + 1 >= page_count}
                        class="grid size-10 place-items-center rounded-lg border border-line disabled:opacity-40"
                        icon={IconData::LUCIDE_CHEVRON_RIGHT}
                        width="18px"
                        height="18px"
                    />
                </div>
            </section>
        </div>
    }
}
