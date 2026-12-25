use super::controller::*;
use crate::app::*;
use crate::statistics::*;
use crate::word_sets::MIN_PRACTICE_WORDS;
use std::collections::HashMap;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_application::statistics::LearningSummary;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::display::MetricCard;
use zipeek_ui::typography::Typography;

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
            (count > 0)
                .then(|| format!("{count} recognized items have unresolved recall mistakes."))
        }
        _ => None,
    };
    let navigator = use_required_navigator();
    let open_review = {
        let navigator = navigator.clone();
        Callback::from(move |_: MouseEvent| {
            if let Err(error) = navigator.push_with_query(
                &Route::PracticeSetup,
                &HashMap::from([("source", "recall-review")]),
            ) {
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
            <section
                class={CARD}
                data-home-learning-state="disabled"
            >
                <div class="flex items-center gap-3">
                    <Icon
                        data={IconData::LUCIDE_ACTIVITY}
                        width="24px"
                        height="24px"
                        class="shrink-0 text-accent"
                    />
                    <div class="min-w-0 flex-1 space-y-1">
                        <h2 class={Typography::SectionTitle.class()}>{"Your learning"}</h2>
                        <p class={Typography::BodyMuted.class()}>{"Enable learning history to track progress and review mistakes."}</p>
                    </div>
                    <IconButton
                        class={ACTION}
                        on_click={open_settings}
                        label="Enable learning"
                        title="Enable learning"
                        data={DataAttributes::default().with("data-home-enable-learning", "")}
                        icon={IconData::LUCIDE_ARROW_RIGHT}
                        width="20px"
                        height="20px"
                    />
                </div>
            </section>
        },
        HomeLearningState::Loading => html! {
            <section
                class={CARD}
                data-home-learning-state="loading"
                role="status"
                aria-busy="true"
            >
                <span class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px" />{"Loading your learning progress…"}</span>
            </section>
        },
        HomeLearningState::Simulating => html! {
            <section
                class={CARD}
                data-home-learning-state="simulating"
                role="status"
            >
                <h2 class={Typography::Heading.class()}>{"Learning simulation in progress"}</h2>
                <p class="mt-1 text-sm text-muted">{"Your dashboard will refresh when the simulator finishes or stops."}</p>
            </section>
        },
        HomeLearningState::Empty => html! {
            <section
                class={CARD}
                data-home-learning-state="empty"
            >
                <h2 class={Typography::SectionTitle.class()}>{"Start your learning journey"}</h2>
                <p class="mt-2 text-sm text-muted">{"Learning history is enabled. Complete your first activity to start building your personal progress."}</p>
                <div class="mt-4 flex flex-wrap gap-2">
                    <Link<Route> to={Route::PracticeSetup} classes={ACTION}><Icon data={IconData::LUCIDE_PLAY} width="16px" height="16px" />{"Start practice"}</Link<Route>>
                    <Link<Route> to={Route::Courses} classes="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-4 text-sm font-medium hover:border-accent focus-visible:outline-2 focus-visible:outline-accent">{"Explore courses"}</Link<Route>>
                </div>
            </section>
        },
        HomeLearningState::Available(summary) => {
            learning_summary(&summary, review_hint.as_deref(), review_count, open_review)
        }
        HomeLearningState::PreferenceFailed(error) => failure(&error, retry),
        HomeLearningState::Failed(error) => failure(&error.to_string(), retry),
    };
    content
}

fn failure(message: &str, retry: Callback<MouseEvent>) -> Html {
    html! {
        <section
            class={CARD}
            data-home-learning-state="failed"
            role="alert"
        >
            <h2 class={Typography::Heading.class()}>{"Learning progress is unavailable"}</h2>
            <p class="mt-1 break-words text-sm text-muted">{message.to_owned()}</p>
            <Button
                class="mt-3 inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm hover:border-accent focus-visible:outline-2 focus-visible:outline-accent"
                on_click={retry}
                data={DataAttributes::default().with("data-home-learning-retry", "")}
            >
                <Icon
                    data={IconData::LUCIDE_REFRESH_CW}
                    width="16px"
                    height="16px"
                />{"Try again"}
            </Button>
        </section>
    }
}

fn learning_summary(
    summary: &LearningSummary,
    review_hint: Option<&str>,
    review_count: usize,
    open_review: Callback<MouseEvent>,
) -> Html {
    let today = summary.today.as_ref();
    let today_sessions = today.map_or(0, |row| row.sessions);
    let today_attempts = today.map_or(0, |row| row.attempts);
    let today_games = today.map_or(0, |row| row.games);
    let today_events = today.map_or(0, |row| row.events);
    html! {
        <section
            class={CARD}
            data-home-learning-state="available"
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class={Typography::SectionTitle.class()}>{"Today's activity"}</h2>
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
                <h3 class={Typography::SmallHeading.class()}>{"Your learning so far"}</h3>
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
                    <p class={Typography::Caption.class()}>{review_hint.unwrap_or("Inspect recorded mistakes and recognition gaps in Statistics.").to_owned()}</p>
                </div>
                if review_count >= MIN_PRACTICE_WORDS {
                    <Button
                        class={ACTION}
                        on_click={open_review}
                    >{"Practice recall review"}</Button>
                }
                <Link<Route> to={Route::Stats} classes="inline-flex items-center gap-1 text-sm text-accent hover:underline focus-visible:outline-2 focus-visible:outline-accent">{"View evidence"}<Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="15px" height="15px" /></Link<Route>>
            </div>
        </section>
    }
}

fn metric(label: &'static str, value: usize, key: &'static str) -> Html {
    html! {
        <MetricCard
            label={label}
            value={value.to_string()}
            value_data={DataAttributes::default().with("data-home-metric", key)}
        />
    }
}
