mod totals;

use totals::SummaryTotals;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::app::routing::Route;
use crate::practice::history::CompletionDisposition;
use crate::practice::session_store::PracticeSession;

pub(super) fn render(
    saved: &PracticeSession,
    history_result: &Option<Result<CompletionDisposition, String>>,
    retry_history: &Callback<MouseEvent>,
) -> Html {
    let totals =
        SummaryTotals::from_outcomes(saved.steps.iter().filter_map(|step| step.outcome.as_ref()));
    let unreported = totals.completed - totals.mistake_reports;
    let unassessed = totals.completed - totals.assessed();
    html! {
        <section
            class="mx-auto flex min-h-[34rem] w-full max-w-3xl flex-col justify-center gap-4 rounded-2xl border border-line bg-surface/95 p-4 shadow-sm sm:p-6"
            data-practice-local-summary=""
            aria-labelledby="practice-complete-heading"
        >
            <h1 id="practice-complete-heading" class="text-center text-2xl font-bold tracking-tight text-ink sm:text-3xl">{"Practice complete!"}</h1>
            <dl class="grid grid-cols-2 gap-4 rounded-xl border border-line bg-raised/50 p-4 text-center">
                <div>
                    <dt class="text-sm text-muted">{"Exercises completed"}</dt>
                    <dd class="mt-1 text-3xl font-bold tabular-nums text-ink" data-practice-completion-count=""><span data-practice-completed="">{totals.completed}</span></dd>
                </div>
                <div>
                    <dt class="text-sm text-muted">{if unreported > 0 && totals.mistake_reports > 0 { "Reported mistakes" } else { "Mistakes" }}</dt>
                    <dd class="mt-1 text-3xl font-bold tabular-nums text-ink" data-practice-mistakes="">
                        {if totals.mistake_reports > 0 { totals.mistakes.to_string() } else { "Unavailable".to_owned() }}
                    </dd>
                </div>
            </dl>
            if unreported > 0 {
                <p class="text-xs text-muted" data-practice-mistakes-coverage="">{format!("{unreported} exercise(s) did not report mistakes.")}</p>
            }
            <section class="space-y-3" aria-label="Exercise verdicts" data-practice-verdicts="">
                if totals.assessed() > 0 {
                    <div class="space-y-3" data-practice-verdict-bar="">
                        {for [("Correct", totals.correct, IconData::LUCIDE_CHECK, "correct", "bg-accent"), ("Partially correct", totals.partial, IconData::LUCIDE_MINUS, "partial", "bg-accent/60"), ("Incorrect", totals.incorrect, IconData::LUCIDE_X, "incorrect", "bg-accent/35")].into_iter().map(|(label, count, icon, key, fill)| html! {
                            <div class="flex items-center gap-3">
                                <Icon data={icon} width="18" height="18" class="text-accent" />
                                <div class="min-w-0 flex-1 space-y-1">
                                    <div class="flex justify-between gap-2 text-sm"><span>{label}</span><strong class="tabular-nums" data-practice-verdict-correct={(key == "correct").then_some("")} data-practice-verdict-partial={(key == "partial").then_some("")} data-practice-verdict-incorrect={(key == "incorrect").then_some("")}>{count}</strong></div>
                                    <div class="h-2 overflow-hidden rounded-full bg-raised" role="img" aria-label={format!("{label}: {count} of {} assessed", totals.assessed())}>
                                        <div class={classes!("h-full", "rounded-full", fill)} style={format!("width: {}%", totals.verdict_width(count))} />
                                    </div>
                                </div>
                            </div>
                        })}
                    </div>
                } else {
                    <p class="text-sm text-muted" data-practice-verdicts-empty="">{"These exercises did not report correctness results."}</p>
                }
                if unassessed > 0 && totals.assessed() > 0 {
                    <p class="text-xs text-muted" data-practice-unassessed-count="">{format!("{unassessed} exercise(s) did not report correctness results.")}</p>
                }
                if totals.skipped > 0 {
                    <p class="text-xs text-muted">{"Skipped: "}<span data-practice-skipped="">{totals.skipped}</span></p>
                }
            </section>
            if !matches!(history_result, Some(Ok(CompletionDisposition::Recorded))) {
            <aside
                class="flex w-full items-start gap-2 px-1 text-left text-xs leading-5 text-muted"
                role="status"
                aria-live="polite"
                aria-label="Learning history notice"
                data-practice-history-notice=""
            >
                <Icon data={IconData::LUCIDE_INFO} width="16" height="16" />
                <div class="min-w-0 flex-1 space-y-2">
                    {
                        match history_result {
                            None => html! {
                                <p>{"Saving results. Your session remains available until saving finishes."}</p>
                            },
                            Some(Ok(CompletionDisposition::Recorded)) => Html::default(),
                            Some(Ok(CompletionDisposition::NotRecorded)) => html! {
                                <p>{"History is off. Results were not saved."}</p>
                            },
                            Some(Err(error)) => html! {
                                <>
                                    <p role="alert">{format!("Your session is still available for recovery: {error}")}</p>
                                    <button
                                        type="button"
                                        class="rounded-lg border border-line px-3 py-2 font-semibold text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                        onclick={(*retry_history).clone()}
                                        data-practice-history-retry=""
                                    >
                                        {"Retry saving results"}
                                    </button>
                                </>
                            },
                        }
                    }
                </div>
            </aside>
            }
            <nav class="flex w-full flex-col gap-3 sm:flex-row" aria-label="After practice">
                <Link<Route>
                    to={Route::PracticeSetup}
                    classes="inline-flex min-h-12 flex-1 items-center justify-center gap-2 rounded-xl bg-brand-action px-5 py-3 font-semibold text-white shadow-sm transition-colors hover:bg-brand-hover focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                >
                    <Icon data={IconData::LUCIDE_ROTATE_CCW} width="18" height="18" />
                    {"Practice again"}
                </Link<Route>>
                <Link<Route>
                    to={Route::Browse}
                    classes="inline-flex min-h-12 flex-1 items-center justify-center gap-2 rounded-xl border border-line bg-surface px-5 py-3 font-semibold text-ink transition-colors hover:bg-accent-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                >
                    <Icon data={IconData::LUCIDE_BOOK_OPEN} width="18" height="18" />
                    {"Explore vocabulary"}
                </Link<Route>>
            </nav>
        </section>
    }
}
