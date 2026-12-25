use zipeek_ui::typography::Typography;
mod totals;

use totals::SummaryTotals;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use crate::app::Route;
use zipeek_application::practice::session::CompletionDisposition;
use zipeek_application::practice::session::PracticeSession;

use super::content::CompletionFeedback;
use super::replay::ReplayState;

pub fn render(saved: &PracticeSession, feedback: &CompletionFeedback) -> Html {
    let history_result = &feedback.result;
    let retry_history = &feedback.retry;
    let replay = &feedback.replay;
    let on_replay = {
        let replay = (*replay).clone();
        Callback::from(move |_: MouseEvent| replay.replay())
    };
    let totals =
        SummaryTotals::from_outcomes(saved.steps.iter().filter_map(|step| step.outcome.as_ref()));
    let unreported = totals.completed - totals.mistake_reports;
    let unassessed = totals.completed - totals.assessed();
    html! {
        <section
            class="mx-auto flex w-full max-w-3xl flex-col gap-4 rounded-2xl border border-line bg-surface/95 p-4 shadow-sm sm:p-6"
            data-practice-local-summary=""
            aria-label="Practice complete"
        >
            <dl class="grid grid-cols-2 gap-4 rounded-xl border border-line bg-raised/50 p-4 text-center">
                <div>
                    <dt
                        class="flex justify-center text-muted"
                        title="Exercises completed"
                    ><Icon data={IconData::LUCIDE_CHECK} width="22" height="22" /><span class="sr-only">{"Exercises completed"}</span></dt>
                    <dd
                        class="mt-1 text-3xl font-bold tabular-nums text-ink"
                        data-practice-completion-count=""
                    ><span data-practice-completed="">{totals.completed}</span></dd>
                </div>
                <div>
                    <dt
                        class="flex justify-center text-muted"
                        title={if unreported > 0 && totals.mistake_reports > 0 { "Reported mistakes" } else { "Mistakes" }}
                    ><Icon data={IconData::LUCIDE_X} width="22" height="22" /><span class="sr-only">{if unreported > 0 && totals.mistake_reports > 0 { "Reported mistakes" } else { "Mistakes" }}</span></dt>
                    <dd
                        class="mt-1 text-3xl font-bold tabular-nums text-ink"
                        data-practice-mistakes=""
                    >
                        {if totals.mistake_reports > 0 { totals.mistakes.to_string() } else { "Unavailable".to_owned() }}
                    </dd>
                </div>
            </dl>
            if unreported > 0 {
                <p
                    class={Typography::Caption.class()}
                    data-practice-mistakes-coverage=""
                >{format!("{unreported} exercise(s) did not report mistakes.")}</p>
            }
            <section
                class="space-y-3"
                aria-label="Exercise verdicts"
                data-practice-verdicts=""
            >
                if totals.assessed() > 0 {
                    <div
                        class="flex h-5 gap-1 overflow-hidden rounded-lg"
                        data-practice-verdict-bar=""
                        role="img"
                        aria-label={format!("Correct: {}, partially correct: {}, incorrect: {}", totals.correct, totals.partial, totals.incorrect)}
                    >
                        {for [("Correct", totals.correct, "bg-practice-correct"), ("Partially correct", totals.partial, "bg-practice-partial"), ("Incorrect", totals.incorrect, "bg-practice-incorrect")].into_iter().filter(|(_, count, _)| *count > 0).map(|(label, count, fill)| html! {
                            <div
                                class={classes!("min-w-0", "rounded-sm", fill)}
                                style={format!("flex: {count} 1 0%")}
                                title={format!("{label}: {count}")}
                                data-practice-verdict-segment={label}
                            />
                        })}
                    </div>
                    <div
                        class="grid grid-cols-3 gap-2 text-sm"
                        aria-label="Verdict counts"
                    >
                        {for [("Correct", totals.correct, IconData::LUCIDE_CHECK, "correct", "text-practice-correct"), ("Partially correct", totals.partial, IconData::LUCIDE_MINUS, "partial", "text-practice-partial"), ("Incorrect", totals.incorrect, IconData::LUCIDE_X, "incorrect", "text-practice-incorrect")].into_iter().map(|(label, count, icon, key, color)| html! {
                            <div
                                class="flex items-center justify-center gap-2"
                                title={label}
                            >
                                <Icon
                                    data={icon}
                                    width="18"
                                    height="18"
                                    class={color}
                                />
                                <span class="sr-only">{label}</span>
                                <strong
                                    class="tabular-nums"
                                    data-practice-verdict-correct={(key == "correct").then_some("")}
                                    data-practice-verdict-partial={(key == "partial").then_some("")}
                                    data-practice-verdict-incorrect={(key == "incorrect").then_some("")}
                                >{count}</strong>
                            </div>
                        })}
                    </div>
                } else {
                    <p
                        class={Typography::BodyMuted.class()}
                        data-practice-verdicts-empty=""
                    >{"These exercises did not report correctness results."}</p>
                }
                if unassessed > 0 && totals.assessed() > 0 {
                    <p
                        class={Typography::Caption.class()}
                        data-practice-unassessed-count=""
                    >{format!("{unassessed} exercise(s) did not report correctness results.")}</p>
                }
                if totals.skipped > 0 {
                    <p class={Typography::Caption.class()}>{"Skipped: "}<span data-practice-skipped="">{totals.skipped}</span></p>
                }
            </section>
            if matches!(history_result, Some(Err(_))) {
            <aside
                class="flex w-full items-start gap-2 px-1 text-left text-xs leading-5 text-muted"
                role="status"
                aria-live="polite"
                aria-label="Learning history notice"
                data-practice-history-notice=""
            >
                <Icon
                    data={IconData::LUCIDE_INFO}
                    width="16"
                    height="16"
                />
                <div class="min-w-0 flex-1 space-y-2">
                    {
                        match history_result {
                            None => Html::default(),
                            Some(Ok(CompletionDisposition::Recorded)) => Html::default(),
                            Some(Ok(CompletionDisposition::NotRecorded)) => Html::default(),
                            Some(Err(error)) => html! {
                                <>
                                    <p role="alert">{format!("Your session is still available for recovery: {error}")}</p>
                                    <Button
                                        class="rounded-lg border border-line px-3 py-2 font-semibold text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                        on_click={(*retry_history).clone()}
                                        data={DataAttributes::default().with("data-practice-history-retry", "")}
                                    >
                                        {"Retry saving results"}
                                    </Button>
                                </>
                            },
                        }
                    }
                </div>
            </aside>
            }
            if replay.state() == ReplayState::Failed {
                <p
                    role="alert"
                    class="text-center text-sm text-muted"
                >{"Could not restart practice. Try again."}</p>
            }
            <nav
                class="flex justify-center gap-3"
                aria-label="After practice"
            >
                <Button
                    class="grid size-12 place-items-center rounded-xl bg-brand-action text-white hover:bg-brand-hover disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent"
                    label="Practice again"
                    title="Practice again"
                    disabled={matches!(replay.state(), ReplayState::Unavailable | ReplayState::Launching)}
                    on_click={on_replay}
                    data={DataAttributes::default().with("data-practice-replay", "")}
                >
                    if replay.state() == ReplayState::Launching {
                        <span
                            class="loading-spinner"
                            aria-hidden="true"
                        />
                    } else {
                        <Icon
                            data={IconData::LUCIDE_ROTATE_CCW}
                            width="20"
                            height="20"
                        />
                    }
                </Button>
                <span title="Explore vocabulary">
                    <Link<Route> to={Route::Browse} classes="grid size-12 place-items-center rounded-xl border border-line hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon
                            data={IconData::LUCIDE_BOOK_OPEN}
                            width="20"
                            height="20"
                        />
                        <span class="sr-only">{"Explore vocabulary"}</span>
                    </Link<Route>>
                </span>
                <span title="Home">
                    <Link<Route> to={Route::Home} classes="grid size-12 place-items-center rounded-xl border border-line hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon
                            data={IconData::LUCIDE_HOME}
                            width="20"
                            height="20"
                        />
                        <span class="sr-only">{"Home"}</span>
                    </Link<Route>>
                </span>
            </nav>
        </section>
    }
}
