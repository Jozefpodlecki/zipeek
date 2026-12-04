use super::controller::{HomeLearningState, use_home_learning};
use crate::app::{Route, use_required_navigator};
use crate::statistics::{AnalysisState, LearningSummary, use_pedagogy_analysis};
use std::collections::HashMap;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

const CARD: &str = "rounded-xl border border-line bg-surface p-4 sm:p-5";
const ACTION: &str = "inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-brand-action px-4 py-2 text-sm font-semibold text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";

#[function_component(LearningDashboard)]
pub fn learning_dashboard() -> Html {
    let (state, retry) = use_home_learning();
    let analysis = use_pedagogy_analysis();
    let review_count = match &analysis.state {
        AnalysisState::Ready(result) => result.review_word_ids().count(),
        _ => 0,
    };
    let review_hint = match &analysis.state {
        AnalysisState::Ready(result) => {
            let count = result.review_items().count();
            (count > 0).then(|| format!("{count} recognized items have unresolved recall mistakes."))
        }
        _ => None,
    };
    let navigator = use_required_navigator();
    let open_review = {
        let navigator = navigator.clone();
        Callback::from(move |_: MouseEvent| {
            if let Err(error) = navigator.push_with_query(&Route::PracticeSetup, &HashMap::from([("source", "recall-review")])) {
                log::warn!("Could not open recall review: {error}");
            }
        })
    };
    let open_settings = Callback::from(move |_: MouseEvent| {
        let params = HashMap::from([("section", "learning")]);
        if let Err(error) = navigator.push_with_query(&Route::Settings, &params) {
            log::warn!("Could not open learning settings: {error}");
        }
    });
    let content = match state {
        HomeLearningState::Disabled => html! {
            <section class={CARD} data-home-learning-state="disabled">
                <div class="flex items-start gap-3">
                    <span class="rounded-lg bg-accent-soft p-2 text-accent">
                        <Icon data={IconData::LUCIDE_LAYOUT_GRID} width="24px" height="24px" />
                    </span>
                    <div class="min-w-0 space-y-2">
                        <h2 class="text-lg font-semibold">{"Make your learning personal"}</h2>
                        <p class="text-sm text-muted">{"Enable learning history to see your recorded progress, recognition evidence and practice gaps."}</p>
                    </div>
                </div>
                <div class="mt-4 grid gap-2 text-sm sm:grid-cols-2">
                    {for [(IconData::LUCIDE_BOOK_OPEN, "Track vocabulary and Hanzi"), (IconData::LUCIDE_LAYOUT_GRID, "Explore your learning statistics"), (IconData::LUCIDE_REFRESH_CW, "Review mistakes and practice gaps"), (IconData::LUCIDE_SETTINGS, "Keep learning history on this device")].into_iter().map(|(icon, label)| html! {
                        <div class="flex items-center gap-2"><span class="text-accent"><Icon data={icon} width="17px" height="17px" /></span>{label}</div>
                    })}
                </div>
                <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3">
                    <p class="text-xs text-muted">{"Optional. You can change this in Settings at any time."}</p>
                    <button type="button" class={ACTION} onclick={open_settings} data-home-enable-learning="">{"Enable learning"}</button>
                </div>
            </section>
        },
        HomeLearningState::Loading => html! {
            <section class={CARD} data-home-learning-state="loading" role="status" aria-busy="true">
                <span class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px" />{"Loading your learning progress…"}</span>
            </section>
        },
        HomeLearningState::Simulating => html! {
            <section class={CARD} data-home-learning-state="simulating" role="status">
                <h2 class="font-semibold">{"Learning simulation in progress"}</h2>
                <p class="mt-1 text-sm text-muted">{"Your dashboard will refresh when the simulator finishes or stops."}</p>
            </section>
        },
        HomeLearningState::Empty => html! {
            <section class={CARD} data-home-learning-state="empty">
                <h2 class="text-lg font-semibold">{"Start your learning journey"}</h2>
                <p class="mt-2 text-sm text-muted">{"Learning history is enabled. Complete your first activity to start building your personal progress."}</p>
                <div class="mt-4 flex flex-wrap gap-2">
                    <Link<Route> to={Route::PracticeSetup} classes={ACTION}><Icon data={IconData::LUCIDE_PLAY} width="16px" height="16px" />{"Start practice"}</Link<Route>>
                    <Link<Route> to={Route::Courses} classes="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-4 text-sm font-medium hover:border-accent focus-visible:outline-2 focus-visible:outline-accent">{"Explore courses"}</Link<Route>>
                </div>
            </section>
        },
        HomeLearningState::Available(summary) => learning_summary(&summary, review_hint.as_deref(), review_count, open_review),
        HomeLearningState::PreferenceFailed(error) => failure(&error, retry),
        HomeLearningState::Failed(error) => failure(&error.to_string(), retry),
    };
    content
}

fn failure(message: &str, retry: Callback<MouseEvent>) -> Html {
    html! {
        <section class={CARD} data-home-learning-state="failed" role="alert">
            <h2 class="font-semibold">{"Learning progress is unavailable"}</h2>
            <p class="mt-1 break-words text-sm text-muted">{message.to_owned()}</p>
            <button type="button" class="mt-3 inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm hover:border-accent focus-visible:outline-2 focus-visible:outline-accent" onclick={retry} data-home-learning-retry="">
                <Icon data={IconData::LUCIDE_REFRESH_CW} width="16px" height="16px" />{"Try again"}
            </button>
        </section>
    }
}

fn learning_summary(summary: &LearningSummary, review_hint: Option<&str>, review_count: usize, open_review: Callback<MouseEvent>) -> Html {
    let today = summary.today.as_ref();
    let today_sessions = today.map_or(0, |row| row.sessions);
    let today_attempts = today.map_or(0, |row| row.attempts);
    let today_games = today.map_or(0, |row| row.games);
    let today_events = today.map_or(0, |row| row.events);
    html! {
        <section class={CARD} data-home-learning-state="available">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class="text-lg font-semibold">{"Today's activity"}</h2>
                <Link<Route> to={Route::Stats} classes="inline-flex items-center gap-1 text-sm text-accent hover:underline focus-visible:outline-2 focus-visible:outline-accent">{"Statistics"}<Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="15px" height="15px" /></Link<Route>>
            </div>
            if today_events == 0 && today_attempts == 0 {
                <p class="mt-2 text-sm text-muted">{"No recorded activity today. A short practice session is a good place to start."}</p>
            } else {
                <div class="mt-3 grid grid-cols-3 gap-3">
                    {metric("Practice sessions", today_sessions, "today-sessions")}
                    {metric("Attempts", today_attempts, "today-attempts")}
                    {metric("Games", today_games, "today-games")}
                </div>
            }
            <div class="mt-4 border-t border-line pt-4">
                <h3 class="text-sm font-semibold">{"Your learning so far"}</h3>
                <div class="mt-3 grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-4">
                    {metric("Active days", summary.overview.active_days, "active-days")}
                    {metric("Items encountered", summary.overview.items, "items")}
                    {metric("Recognized words", summary.recognition.vocabulary.stages[7].items, "recognized-words")}
                    {metric("Recognized Hanzi", summary.recognition.hanzi.stages[7].items, "recognized-hanzi")}
                </div>
                <p class="mt-3 text-xs text-muted">{"Based on recorded activity and recognition evidence, not overall proficiency."}</p>
            </div>
            <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3">
                <div class="min-w-0">
                    <h3 class="text-sm font-medium">{"Review your learning"}</h3>
                    <p class="text-xs text-muted">{review_hint.unwrap_or("Inspect recorded mistakes and recognition gaps in Statistics.").to_owned()}</p>
                </div>
                if review_count >= crate::word_sets::MIN_PRACTICE_WORDS {
                    <button type="button" class={ACTION} onclick={open_review}>{"Practice recall review"}</button>
                }
                <Link<Route> to={Route::Stats} classes="inline-flex items-center gap-1 text-sm text-accent hover:underline focus-visible:outline-2 focus-visible:outline-accent">{"View evidence"}<Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="15px" height="15px" /></Link<Route>>
            </div>
        </section>
    }
}

fn metric(label: &'static str, value: usize, key: &'static str) -> Html {
    html! {
        <div class="min-w-0">
            <p class="text-xl font-semibold tabular-nums" data-home-metric={key}>{value}</p>
            <p class="text-xs text-muted">{label}</p>
        </div>
    }
}
