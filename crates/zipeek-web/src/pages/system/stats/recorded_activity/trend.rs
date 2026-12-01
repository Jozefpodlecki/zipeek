use std::collections::BTreeMap;

use chrono::Duration;
use yew::prelude::*;

use super::projection::{ActivitySnapshot, DailyActivity};

#[derive(Properties, PartialEq)]
pub(super) struct ActivityTrendProps {
    pub snapshot: ActivitySnapshot,
}

fn last_four_weeks(snapshot: &ActivitySnapshot) -> Vec<DailyActivity> {
    let Some(last) = snapshot.daily_activity.last().map(|day| day.date) else {
        return Vec::new();
    };
    let indexed: BTreeMap<_, _> = snapshot
        .daily_activity
        .iter()
        .map(|day| (day.date, day))
        .collect();

    (0..28)
        .rev()
        .filter_map(|offset| last.checked_sub_signed(Duration::days(offset)))
        .map(|date| indexed.get(&date).copied().cloned().unwrap_or(DailyActivity {
            date,
            ..DailyActivity::default()
        }))
        .collect()
}

#[function_component(ActivityTrend)]
pub(super) fn activity_trend(props: &ActivityTrendProps) -> Html {
    let days = last_four_weeks(&props.snapshot);
    let maximum = days.iter().map(|day| day.steps).max().unwrap_or(1).max(1);
    let peak = days.iter().map(|day| day.sessions).max().unwrap_or(0);
    let active = days.iter().filter(|day| day.sessions > 0).count();
    html! {
        <section data-stats-daily-activity="" class="rounded-xl border border-line bg-surface p-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h3 class="font-semibold text-ink">{"Recent practice activity"}</h3>
                    <p class="text-xs text-muted">{"Last 28 calendar days ending at the most recent saved session · UTC"}</p>
                </div>
                <span class="text-xs tabular-nums text-muted">{format!("{active} active days · peak {peak} sessions")}</span>
            </div>
            <div class="mt-5 flex h-32 items-end gap-1 border-b border-line pb-1" aria-label="Daily saved Practice activity">
                {for days.iter().map(|day| {
                    let height = day.steps * 100 / maximum;
                    let date = day.date.format("%d %b %Y").to_string();
                    let title = format!("{date}: {} steps, {} sessions, {} correct assessments", day.steps, day.sessions, day.correct);
                    html! {
                        <div
                            key={day.date.to_string()}
                            class="group relative flex h-full min-w-0 flex-1 items-end"
                            title={title.clone()}
                            data-stats-activity-date={day.date.to_string()}
                            data-stats-activity-steps={day.steps.to_string()}
                        >
                            <div class="w-full rounded-t-sm bg-accent/70 transition-[height] motion-reduce:transition-none" style={format!("height: {}%", height.max(if day.steps == 0 { 0 } else { 3 }))} />
                        </div>
                    }
                })}
            </div>
            <div class="mt-2 flex justify-between text-xs text-muted">
                <span>{days.first().map(|day| day.date.format("%d %b").to_string()).unwrap_or_default()}</span>
                <span>{days.last().map(|day| day.date.format("%d %b").to_string()).unwrap_or_default()}</span>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn timeline_includes_zero_activity_calendar_days() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let snapshot = ActivitySnapshot {
            daily_activity: vec![DailyActivity {
                date,
                sessions: 2,
                steps: 20,
                ..DailyActivity::default()
            }],
            ..ActivitySnapshot::default()
        };
        let days = last_four_weeks(&snapshot);
        assert_eq!(days.len(), 28);
        assert_eq!(days.iter().filter(|day| day.sessions != 0).count(), 1);
        assert_eq!(days.last().map(|day| day.date), Some(date));
    }
}
