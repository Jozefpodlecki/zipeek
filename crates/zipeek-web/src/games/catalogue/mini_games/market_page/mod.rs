use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;
mod components;
mod state;
use crate::games::recording::use_game_recording;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use components::{MarketPricePrompt, MarketSetup};
use state::{MarketController, PageAction};
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::progress::LinearProgress;

use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::mini_games::market::MarketAction;

fn random_seed() -> Result<u64, String> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(u64::from_le_bytes(bytes))
}

fn market_progress(completed: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        completed.min(total) * 100 / total
    }
}

#[function_component(MarketBargainPage)]
pub fn market_page() -> Html {
    let state = use_reducer_eq(MarketController::default);
    let speech = use_speech_service();
    let recording = use_game_recording(
        state.playing,
        state
            .game
            .complete()
            .then(|| RecordedGameDetails::MarketBargain {
                questions: state.game.questions.len(),
                correct: state.game.step,
                mistakes: state.game.mistakes,
                difficulty: state.game.difficulty.label().into(),
                support: state.game.support.label().into(),
            }),
    );
    let on_difficulty = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(PageAction::Difficulty(value)))
    };
    let on_support = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(PageAction::Support(value)))
    };
    let on_start = {
        let state = state.clone();
        let speech = speech.clone();
        Callback::from(move |_: MouseEvent| match random_seed() {
            Ok(seed) => {
                let _ = speech.cancel();
                state.dispatch(PageAction::Start(seed));
            }
            Err(error) => state.dispatch(PageAction::SetupError(format!(
                "Could not generate prices: {error}"
            ))),
        })
    };
    let on_restart = on_start.clone();
    let on_setup = {
        let state = state.clone();
        let speech = speech.clone();
        Callback::from(move |_: MouseEvent| {
            let _ = speech.cancel();
            state.dispatch(PageAction::Setup);
        })
    };
    let on_listen = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(question) = state.game.current() {
                let error = speech
                    .speak_mandarin(&question.prompt)
                    .err()
                    .map(|_| "Audio playback unavailable".to_owned());
                state.dispatch(PageAction::AudioError(error));
            }
        })
    };
    let on_reveal = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(PageAction::Game(MarketAction::RevealHelp))
        })
    };
    let on_continue = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(PageAction::Game(MarketAction::Continue))
        })
    };
    let on_answer = {
        let state = state.clone();
        Callback::from(move |index: usize| {
            state.dispatch(PageAction::Game(MarketAction::Answer(index)))
        })
    };
    let completed = state.game.step.min(state.game.questions.len());
    let total = state.game.questions.len();
    let progress_percent = market_progress(completed, total);

    html! {
        <main
            data-component="market-bargain-page"
            data-state={if !state.playing { "setup" } else if state.game.complete() { "complete" } else { "playing" }}
            class="mx-auto w-full max-w-3xl px-4 py-8"
        >
            {recording}
            if !state.playing {
                <MarketSetup
                    difficulty={state.difficulty}
                    support={state.support}
                    on_support={on_support}
                    on_difficulty={on_difficulty}
                    on_start={on_start}
                    error={state.setup_error.clone()}
                />
            } else {
                <section
                    data-market-bargain=""
                    class="space-y-6 rounded-2xl border border-line bg-surface p-5 sm:p-8"
                >
                    <PageHeader
                        title="Market Bargain"
                        description={format!("{} · {}", state.game.difficulty.label(), state.game.support.label())}
                    >
                        <IconButton
                            on_click={on_setup}
                            title="Change settings"
                            label="Change settings"
                            class="inline-flex size-11 items-center justify-center rounded-xl border border-line text-muted transition-colors hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                            data={DataAttributes::default().with("data-market-settings", "").with("data-action", "market-change-settings")}
                            icon={IconData::LUCIDE_SETTINGS}
                            width="20"
                            height="20"
                        />
                    </PageHeader>
                    <div class="space-y-2">
                        <div class="flex items-center justify-between gap-3 text-sm text-muted">
                            <span data-game-progress="">{if state.game.complete() { format!("{total} of {total} complete") } else { format!("Round {} of {total}", completed + 1) }}</span>
                            <span>{format!("{} mistakes", state.game.mistakes)}</span>
                        </div>
                        <LinearProgress
                            label="Prices completed"
                            maximum={total.to_string()}
                            value={completed.to_string()}
                            class="h-2.5 w-full overflow-hidden rounded-full bg-raised"
                        >
                            <div
                                class="h-full rounded-full bg-brand-action transition-[width] duration-300 motion-reduce:transition-none"
                                style={format!("width: {progress_percent}%")}
                            />
                        </LinearProgress>
                    </div>
                    if state.game.complete() {
                        <div
                            data-game-complete=""
                            class="space-y-4 text-center"
                        >
                            <h2 class="text-xl font-bold">{"Market complete"}</h2>
                            <p
                                data-market-assisted-count=""
                                class={Typography::BodyMuted.class()}
                            >{format!("{} answers used revealed help", state.game.assisted_rounds)}</p>
                            <Button
                                on_click={on_restart}
                                class="rounded-xl bg-brand-action px-5 py-3 text-white"
                            >
                                {"Play again"}
                            </Button>
                        </div>
                    } else if let Some(question) = state.game.current() {
                        <p class={Typography::BodyMuted.class()}>{"Listen to the spoken price, then choose the matching amount."}</p>
                        <MarketPricePrompt
                            hanzi={question.prompt.clone()}
                            pinyin={question.pinyin.clone()}
                            support={state.game.support}
                            revealed={state.game.help_revealed || state.game.awaiting_continue}
                            on_listen={on_listen}
                            on_reveal={on_reveal}
                        />
                        if let Some(error) = &state.audio_error {
                            <p
                                role="alert"
                                class="text-rose-400"
                            >{error.clone()}</p>
                        }
                        <div class={GridStyle::ThreeColumns.class()}>
                            {for question.choices.iter().enumerate().map(|(index, choice)| {
                                let onclick = on_answer.reform(move |_: MouseEvent| index);
                                html! {
                                    <Button
                                        key={index}
                                        disabled={state.game.awaiting_continue || state.game.rejected.contains(&index)}
                                        on_click={onclick}
                                        class={if state.game.awaiting_continue && index == question.answer {
                                            "min-h-20 rounded-xl border border-emerald-400 bg-emerald-950/40 px-3 text-2xl font-bold text-emerald-200"
                                        } else {
                                            "min-h-20 rounded-xl border border-line bg-raised px-3 text-2xl font-bold hover:border-accent disabled:opacity-40"
                                        }}
                                        data={DataAttributes::default().with("data-market-choice", index.to_string())}
                                    >
                                        <>{choice.clone()}</>
                                    </Button>
                                }
                            })}
                        </div>
                        if state.game.awaiting_continue {
                            <div
                                data-market-review=""
                                role="status"
                                class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-emerald-500/40 bg-emerald-950/30 p-4"
                            >
                                <div class="space-y-1">
                                    <p class="font-semibold text-emerald-300">{format!("Correct: {}", question.choices[question.answer])}</p>
                                    <p class={Typography::BodyMuted.class()}>{format!("{} · {}", question.prompt, question.pinyin)}</p>
                                </div>
                                <Button
                                    on_click={on_continue}
                                    class="min-h-11 rounded-xl bg-brand-action px-5 py-2 font-semibold text-white"
                                    data={DataAttributes::default().with("data-market-continue", "")}
                                >
                                    {"Continue"}
                                </Button>
                            </div>
                        }
                        if !state.game.awaiting_continue && !state.game.rejected.is_empty() {
                            <p
                                role="status"
                                class="text-amber-400"
                            >{"Try another amount."}</p>
                        }
                    }
                </section>
            }
        </main>
    }
}
