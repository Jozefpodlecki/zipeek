use crate::games::recording::use_game_recording;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use chrono::Utc;
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::GridStyle;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::tone_detective::ToneGame;

#[derive(Properties, PartialEq)]
struct ToneDetectiveWelcomeProps {
    on_start: Callback<MouseEvent>,
}

#[function_component(ToneDetectiveWelcome)]
fn tone_detective_welcome(props: &ToneDetectiveWelcomeProps) -> Html {
    html! {
        <section
            data-component="tone-detective-welcome"
            class="mx-auto flex max-w-xl flex-col items-center gap-5 rounded-2xl border border-line bg-surface p-8 text-center"
        >
            <Icon
                data={IconData::LUCIDE_EAR}
                width="48px"
                height="48px"
            />
            <h2 class={Typography::PageTitleCompact.class()}>{"Hear the tone. Find the answer."}</h2>
            <p class="text-muted">
                {"Listen to a single Mandarin syllable and identify its tone. Each round has 12 questions covering all four tones. Speech playback uses your browser's Mandarin voice."}
            </p>
            <Button
                on_click={props.on_start.clone()}
                class="rounded-xl bg-brand-action px-6 py-3 font-semibold text-white"
                data={DataAttributes::default().with("data-tone-start", "").with("data-action", "start-tone-detective")}
            >
                {"Start game"}
            </Button>
        </section>
    }
}

#[function_component(ToneDetectivePage)]
pub fn tone_detective_page() -> Html {
    let cap_speech = use_speech_service();
    let game = use_state(|| None::<ToneGame>);
    let audio_error = use_state(|| None::<String>);

    let recording = use_game_recording(
        game.is_some(),
        game.as_ref().filter(|round| round.finished()).map(|round| {
            RecordedGameDetails::ToneDetective {
                questions: round.total(),
                correct: round.correct(),
                missed_tones: round
                    .misses()
                    .map(|(prompt, selected)| (prompt.hanzi.to_owned(), selected))
                    .collect(),
            }
        }),
    );
    let on_new_game = {
        let game = game.clone();
        let audio_error = audio_error.clone();
        let speech = cap_speech.clone();
        Callback::from(move |_: MouseEvent| {
            let _ = speech.cancel();
            game.set(Some(ToneGame::new(Utc::now().timestamp_millis() as u64)));
            audio_error.set(None);
        })
    };
    let on_exit = {
        let game = game.clone();
        let audio_error = audio_error.clone();
        let speech = cap_speech.clone();
        Callback::from(move |_: MouseEvent| {
            let _ = speech.cancel();
            game.set(None);
            audio_error.set(None);
        })
    };
    let on_next = {
        let game = game.clone();
        let audio_error = audio_error.clone();
        let speech = cap_speech.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(mut round) = (*game).clone() {
                if round.next() {
                    let _ = speech.cancel();
                    game.set(Some(round));
                    audio_error.set(None);
                }
            }
        })
    };
    let on_listen = {
        let speech = cap_speech.clone();
        let audio_error = audio_error.clone();
        let pronunciation = (*game)
            .as_ref()
            .and_then(ToneGame::prompt)
            .map(|prompt| (prompt.hanzi.to_owned(), prompt.pinyin.to_owned()));
        Callback::from(move |_: MouseEvent| {
            if let Some((hanzi, pinyin)) = &pronunciation {
                match speech.speak_mandarin_with_reading(hanzi, pinyin) {
                    Ok(()) => audio_error.set(None),
                    Err(_) => audio_error.set(Some(
                        "Speech playback is unavailable in this browser.".to_owned(),
                    )),
                }
            }
        })
    };

    let content = match &*game {
        None => html! { <ToneDetectiveWelcome on_start={on_new_game.clone()} /> },
        Some(round) if round.finished() => html! {
            <section
                class="mx-auto flex max-w-xl flex-col items-center gap-5 rounded-2xl border border-line bg-surface p-8 text-center"
                data-tone-finished=""
            >
                <Icon
                    data={IconData::LUCIDE_TROPHY}
                    width="48px"
                    height="48px"
                />
                <h2 class={Typography::PageTitleCompact.class()}>
                    {"Investigation complete"}
                </h2>
                <p
                    class={Typography::PageTitle.class()}
                    data-tone-score=""
                >
                    {format!("{} / {}", round.correct(), round.total())}
                </p>
                <p class="text-muted">
                    {"Your answers are for practice only and do not change learning proficiency."}
                </p>
                {if round.misses().count() > 0 {
                    html! {
                        <section
                            class="w-full text-left"
                            data-tone-missed=""
                        >
                            <h3 class="mb-3 text-lg font-semibold">
                                {"Tones to review"}
                            </h3>
                            <ul class={GridStyle::CompactTwoColumns.class()}>
                                {for round.misses().map(|(prompt, selected)| html! {
                                    <li
                                        key={prompt.hanzi}
                                        class="rounded-xl border border-line bg-raised p-3"
                                    >
                                        <span
                                            lang="zh-Hans"
                                            class={Typography::Subheading.class()}
                                        >
                                            {prompt.hanzi}
                                        </span>
                                        <span class="ml-2 text-sm">
                                            {prompt.pinyin}
                                        </span>
                                        <p class={Typography::BodyMuted.class()}>
                                            {format!("You chose tone {selected}. Correct: tone {}.", prompt.tone)}
                                        </p>
                                    </li>
                                })}
                            </ul>
                        </section>
                    }
                } else {
                    Html::default()
                }}
                <div class="flex flex-wrap justify-center gap-3">
                    <Button
                        on_click={on_new_game.clone()}
                        class="rounded-xl bg-brand-action px-5 py-3 font-semibold text-white"
                        data={DataAttributes::default().with("data-tone-replay", "")}
                    >
                        {"Play again"}
                    </Button>
                    <Button
                        on_click={on_exit}
                        class="rounded-xl border border-line px-5 py-3 font-semibold"
                    >
                        {"Back to setup"}
                    </Button>
                </div>
            </section>
        },
        Some(round) => {
            let prompt = round.prompt().expect("unfinished round has a prompt");
            let answer = round.answer();
            let correct = answer == Some(prompt.tone);
            let buttons = (1..=4u8).map(|tone| {
                let game = game.clone();
                let on_answer = Callback::from(move |_: MouseEvent| {
                    if let Some(mut next) = (*game).clone() {
                        if next.choose(tone) {
                            game.set(Some(next));
                        }
                    }
                });
                let label = match tone {
                    1 => "1 - High level",
                    2 => "2 - Rising",
                    3 => "3 - Low dipping",
                    _ => "4 - Falling",
                };
                let element_classes_1 = classes!(
                    "min-h-16",
                    "rounded-xl",
                    "border",
                    "px-4",
                    "py-3",
                    "font-semibold",
                    "transition-colors",
                    "focus-visible:outline-2",
                    "focus-visible:outline-offset-2",
                    if answer.is_some() && tone == prompt.tone {
                        "border-green-600 bg-green-600/15"
                    } else if answer == Some(tone) {
                        "border-red-500 bg-red-500/15"
                    } else {
                        "border-line bg-raised hover:border-accent"
                    },
                );
                html! {
                    <Button
                        key={tone}
                        disabled={answer.is_some()}
                        pressed={(answer == Some(tone)).to_string()}
                        on_click={on_answer}
                        class={element_classes_1}
                        data={DataAttributes::default().with("data-tone-answer", tone.to_string())}
                    >
                        <>{label}</>
                    </Button>
                }
            });
            html! {
                <section
                    class="mx-auto flex w-full max-w-2xl flex-col gap-5 rounded-2xl border border-line bg-surface p-6 sm:p-8"
                    data-tone-question=""
                >
                    <div class="flex justify-between gap-3 text-sm text-muted">
                        <span>
                            {format!("Question {} of {}", round.completed() + usize::from(answer.is_none()), round.total())}
                        </span>
                        <span>
                            {format!("{} correct", round.correct())}
                        </span>
                    </div>
                    <div class="flex flex-col items-center gap-3 rounded-xl bg-raised p-6 text-center">
                        <p class={Typography::BodyMuted.class()}>
                            {"Listen, then identify the tone"}
                        </p>
                        <p
                            class="text-6xl font-bold"
                            lang="zh-Hans"
                        >
                            {prompt.hanzi}
                        </p>
                        <p class={Typography::BodyMuted.class()}>
                            {prompt.meaning}
                        </p>
                        <Button
                            on_click={on_listen}
                            class="inline-flex min-h-11 items-center gap-2 rounded-xl border border-accent px-5 py-2 font-semibold"
                            data={DataAttributes::default().with("data-tone-listen", "")}
                        >
                            <Icon
                                data={IconData::LUCIDE_VOLUME_2}
                                width="20px"
                                height="20px"
                            />
                            {"Play pronunciation"}
                        </Button>
                        {if let Some(error) = &*audio_error {
                            html! {
                                <p
                                    role="alert"
                                    class="text-sm text-danger"
                                >
                                    {error}
                                </p>
                            }
                        } else {
                            Html::default()
                        }}
                    </div>
                    <div
                        role="group"
                        aria-label="Choose Mandarin tone"
                        class="grid grid-cols-2 gap-3"
                    >
                        {for buttons}
                    </div>
                    {if answer.is_some() {
                        html! {
                            <div
                                class="flex flex-col gap-3 rounded-xl border border-line bg-raised p-4"
                                data-tone-feedback=""
                                role="status"
                            >
                                <p class={Typography::Heading.class()}>
                                    {if correct { "Correct tone" } else { "Not quite" }}
                                </p>
                                <p>
                                    {format!("{} ({}) - tone {}", prompt.hanzi, prompt.pinyin, prompt.tone)}
                                </p>
                                <Button
                                    on_click={on_next}
                                    class="self-start rounded-xl bg-brand-action px-5 py-3 font-semibold text-white"
                                    data={DataAttributes::default().with("data-tone-next", "")}
                                >
                                    <>{if round.completed() == round.total() {
                                        "See results"
                                    } else {
                                        "Next question"
                                    }}</>
                                </Button>
                            </div>
                        }
                    } else {
                        Html::default()
                    }}
                </section>
            }
        }
    };

    html! {
        <main
            data-component="tone-detective"
            data-state={match &*game { None => "setup", Some(round) if round.finished() => "complete", Some(_) => "playing" }}
            class="mx-auto flex w-full max-w-4xl flex-col gap-6 py-5"
        >
            <header class="space-y-2 text-center">
                <p class="text-sm font-semibold text-accent">
                    {"Mandarin listening game"}
                </p>
                <h1 class={Typography::PageTitle.class()}>
                    {"Tone Detective"}
                </h1>
            </header>
            {content}
            {recording}
        </main>
    }
}
