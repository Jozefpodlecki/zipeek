use crate::pages::practice::feedback::ContinueExerciseKind;
use super::{
    audio::AudioPreparation,
    state::{QuizInteractionAction, QuizInteractionState},
    tile::{matching_tile_classes, matching_tile_indicator},
};
use crate::pages::practice::feedback::ContinueExercise;
use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech;
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Properties, PartialEq)]
pub(super) struct MatchingProps {
    pub question: QuizRound,
    pub quiz_format: String,
    pub seed: u64,
    pub reverse_matching: bool,
    pub show_pinyin: bool,
    pub interaction: UseReducerHandle<QuizInteractionState>,
    pub audio: AudioPreparation,
    pub on_pick_pair: Callback<i32>,
    pub on_continue: Callback<MouseEvent>,
}

fn waveform_bar(peak: f32, index: usize, count: usize, progress: f64) -> (f32, bool) {
    let height = 3.0 + peak.clamp(0.0, 1.0) * 23.0;
    let played = count > 0 && (index as f64 + 0.5) / count as f64 <= progress;
    (height, played)
}

#[derive(Properties, PartialEq)]
struct MatchingWaveformProps {
    peaks: Vec<f32>,
    progress: f64,
    duration_seconds: f64,
}

#[function_component(MatchingWaveform)]
fn matching_waveform(props: &MatchingWaveformProps) -> Html {
    html! {
        <span class="flex w-full items-center justify-center gap-3" aria-hidden="true" data-audio-playback-progress={format!("{:.2}", props.progress)}>
            <Icon data={IconData::LUCIDE_PLAY} width="18" height="18" />
            <span class="flex h-9 min-w-0 flex-1 items-center justify-center gap-[2px] overflow-hidden">
                {for props.peaks.iter().enumerate().map(|(index, peak)| {
                    let (height, played) = waveform_bar(*peak, index, props.peaks.len(), props.progress);
                    html! {
                        <span key={index}
                            class={classes!("w-[3px]", "shrink", "min-w-0", "rounded-full", "transition-colors", "duration-75", "motion-reduce:transition-none", if played { "bg-brand-action" } else { "bg-brand-action/30" })}
                            style={format!("height: {height:.1}px")}
                        />
                    }
                })}
            </span>
            <span class="shrink-0 text-xs tabular-nums text-muted">{format!("{:.1}s", props.duration_seconds)}</span>
        </span>
    }
}

#[cfg(test)]
mod waveform_tests {
    use super::waveform_bar;

    #[test]
    fn waveform_progress_tracks_each_segment() {
        assert_eq!(waveform_bar(0.5, 0, 4, 0.0), (14.5, false));
        assert_eq!(waveform_bar(0.5, 0, 4, 0.25), (14.5, true));
        assert!(!waveform_bar(0.5, 3, 4, 0.25).1);
        assert!(waveform_bar(0.5, 3, 4, 1.0).1);
        assert!(!waveform_bar(0.5, 0, 0, 1.0).1);
    }
}

#[function_component(Matching)]
pub(super) fn matching(props: &MatchingProps) -> Html {
    let question = &props.question;
    let interaction = props.interaction.clone();
    let prepared_audio = props.audio.prepared_audio.clone();
    let audio_progress = props.audio.progress.clone();
    let audio_failed_word = props.audio.failed_word.clone();
    let audio_retry = props.audio.retry.clone();
    let on_pick_pair = props.on_pick_pair.clone();
    let on_continue = props.on_continue.clone();
    let active_audio = use_state(|| None::<i32>);
    let playback_progress = use_state_eq(|| 0.0_f64);
    {
        let playback_progress = playback_progress.clone();
        use_effect_with(*active_audio, move |active| {
            let interval = active.map(|_| {
                let playback_progress = playback_progress.clone();
                Interval::new(60, move || {
                    if let Some(fraction) = local_speech::playback_progress() {
                        let fraction = (fraction.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                        playback_progress.set(fraction);
                    }
                })
            });
            move || drop(interval)
        });
    }
    let audio_mode = matches!(props.quiz_format.as_str(), "audio-hanzi" | "audio-meaning");
    let audio_hanzi = props.quiz_format == "audio-hanzi";
    let reverse = props.reverse_matching && !audio_mode;
    let all_matched = interaction.matched.len() == question.words.len();
    let answer_order = if audio_mode {
        let offset = if question.words.len() > 1 {
            1 + (props.seed as usize % (question.words.len() - 1))
        } else {
            0
        };
        question
            .words
            .iter()
            .cycle()
            .skip(offset)
            .take(question.words.len())
            .collect::<Vec<_>>()
    } else {
        question.words.iter().rev().collect::<Vec<_>>()
    };
    let first_label = if reverse { "Answers" } else { "Prompts" };
    let second_label = if reverse { "Prompts" } else { "Answers" };
    if audio_mode && prepared_audio.is_none() {
        html! {
            <div class="mx-auto flex w-full max-w-md flex-col items-center gap-5 py-6 text-center" data-audio-preparing="" aria-busy="true">
                <span class="loading-spinner" aria-hidden="true" />
                <div class="space-y-2">
                    <h2 class="text-lg font-semibold text-ink">{"Preparing..."}</h2>
                    <p role="status" aria-live="polite" class="sr-only" data-audio-preparation-progress="">
                        {format!("{} of {} audio prompts ready", *audio_progress, question.words.len())}
                    </p>
                </div>
                <div class="h-1.5 w-full overflow-hidden rounded-full bg-raised" role="progressbar"
                    aria-label="Audio preparation" aria-valuemin="0"
                    aria-valuemax={question.words.len().to_string()}
                    aria-valuenow={audio_progress.to_string()}>
                    <div class="h-full rounded-full bg-brand-action transition-[width] duration-300 motion-reduce:transition-none"
                        style={format!("width: {}%", *audio_progress * 100 / question.words.len().max(1))} />
                </div>
            </div>
        }
    } else if audio_mode && prepared_audio.as_ref().is_some_and(Result::is_err) {
        let error = prepared_audio
            .as_ref()
            .and_then(|v| v.as_ref().err())
            .cloned()
            .unwrap_or_default();
        let on_retry = {
            let audio_retry = audio_retry.clone();
            Callback::from(move |_: MouseEvent| audio_retry.set(audio_retry.wrapping_add(1)))
        };
        let failed = (*audio_failed_word).clone();
        html! {
            <div class="mx-auto flex w-full max-w-lg flex-col gap-4 py-4" data-audio-preparation-failed="">
                <div class="space-y-1">
                    <h2 class="text-lg font-semibold text-ink">{"Audio could not be prepared"}</h2>
                    <p class="text-sm text-muted" role="alert">{error}</p>
                    {if let Some((index, hanzi)) = failed {
                        html! { <p class="text-sm text-ink" data-audio-failed-word="">
                            {format!("Failed on word {index} of {}: {hanzi}", question.words.len())}
                        </p> }
                    } else { Html::default() }}
                </div>
                <div class="rounded-lg border border-line bg-raised/50 px-4 py-3">
                    <p class="mb-2 text-xs font-medium text-muted">{"Words selected for this round"}</p>
                    <div class="flex flex-wrap gap-2" data-audio-selected-words="">
                        {for question.words.iter().map(|word| html! {
                            <span key={word.id} lang="zh" class="rounded-md border border-line px-2.5 py-1 text-sm font-[family-name:var(--hanzi-font)] text-ink">{&word.hanzi}</span>
                        })}
                    </div>
                </div>
                <button type="button" class="inline-flex min-h-11 w-fit items-center rounded-lg bg-brand-action px-5 py-2 text-sm font-semibold text-white hover:bg-brand-hover focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent" onclick={on_retry}>
                    {"Try again"}
                </button>
            </div>
        }
    } else {
        html! {
            <div class="space-y-4">
                <p role="status" aria-live="polite" data-matching-selection="" class="sr-only">
                    {if all_matched { "All pairs matched".to_owned() } else if let Some(id) = interaction.selected { format!("Prompt {id} selected. Choose the matching answer.") } else { "Choose a prompt to begin".to_owned() }}
                </p>
                <div data-matching-board="" class="grid grid-cols-2 gap-x-2 gap-y-2 sm:gap-x-4" style={format!("grid-template-rows: repeat({}, minmax(5rem, auto));", question.words.len())}>
                    <div role="group" aria-label={first_label} class="grid min-w-0 grid-rows-subgrid gap-2" style={format!("grid-row: span {};", question.words.len())}>
                        {for question.words.iter().map(|word| {
                            let id = word.id;
                            let is_selected = interaction.selected == Some(id);
                            let interaction_for_click = interaction.clone();
                            let active_audio_for_click = active_audio.clone();
                            let progress_for_click = playback_progress.clone();

                            let disabled = interaction.matched.contains(&id);
                            let was_wrong = interaction.last_incorrect.is_some_and(|(left, _)| left == id);
                            let is_hanzi = match props.quiz_format.as_str() {
                                "hanzi-eng" => !reverse,
                                "pinyin-hanzi" => reverse,
                                _ => false,
                            };
                            let playable = if audio_mode {
                                question.words.iter().position(|word| word.id == id)
                                    .and_then(|index| prepared_audio.as_ref().and_then(|value| value.as_ref().ok()).and_then(|items| items.get(index))).map(Clone::clone)
                            } else { None };
                            let on_pick = Callback::from(move |_: MouseEvent| {
                                interaction_for_click.dispatch(QuizInteractionAction::PickPrompt(id));
                                if let Some(audio) = playable.clone() {
                                    progress_for_click.set(0.0);
                                    active_audio_for_click.set(Some(id));
                                    spawn_local(async move {
                                        if let Err(error) = local_speech::play_matching_audio(&audio).await {
                                            log::warn!("Matching audio playback failed: {error:?}");
                                        }
                                    });
                                }
                            });
                            html! {
                                <button
                                    type="button"
                                    key={id}
                                    class={matching_tile_classes(disabled, was_wrong, is_selected)}
                                    data-matching-selected={is_selected.then_some("")}
                                    data-matching-matched={disabled.then_some("")}
                                    aria-pressed={is_selected.to_string()}
                                    aria-label={if audio_mode { format!("Play audio prompt {} and select it", question.words.iter().position(|item| item.id == id).unwrap_or(0) + 1) } else { (if reverse {question.option_for(word)} else {question.prompt_for(word)}).to_owned() }}
                                    disabled={disabled}
                                    onclick={on_pick}
                                >
                                    {matching_tile_indicator(disabled, is_selected, was_wrong)}
                                    {if audio_mode {
                                        let index = question.words.iter().position(|item| item.id == id).unwrap_or(0);
                                        let audio = prepared_audio.as_ref().and_then(|value| value.as_ref().ok()).and_then(|items| items.get(index)).cloned();
                                        if let Some(audio) = audio {
                                            let progress = if *active_audio == Some(id) { *playback_progress } else { 0.0 };
                                            html! { <MatchingWaveform peaks={audio.peaks.clone()} progress={progress} duration_seconds={audio.duration_seconds} /> }
                                        } else { Html::default() }
                                    } else {
                                        let text = if reverse { question.option_for(word) } else { question.prompt_for(word) };
                                        html! {<>
                                            <span lang={if is_hanzi {"zh"} else {"en"}} class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "text-2xl", "sm:text-3xl", "font-semibold", "tracking-wide") } else { classes!("text-base") })}>{text}</span>
                                            {if is_hanzi && props.show_pinyin { html! {<span class="mt-1 block text-center text-sm text-muted">{&word.pinyin}</span>} } else { Html::default() }}
                                        </>}
                                    }}
                                </button>
                            }
                        })}
                    </div>
                    <div role="group" aria-label={second_label} class="grid min-w-0 grid-rows-subgrid gap-2" style={format!("grid-row: span {};", question.words.len())}>
                        {for answer_order.into_iter().map(|word| {
                            let id = word.id;
                            let label = if reverse {
                                question.prompt_for(word)
                            } else {
                                question.option_for(word)
                            }.to_owned();
                            let disabled = interaction.matched.contains(&id);
                            let was_wrong = interaction.last_incorrect.is_some_and(|(_, right)| right == id);
                            let is_hanzi = if audio_mode { audio_hanzi } else { match props.quiz_format.as_str() {
                                "hanzi-eng" => reverse,
                                "pinyin-hanzi" => !reverse,
                                _ => false,
                            }};
                            let on_pick_pair = on_pick_pair.clone();
                            let on_pick = Callback::from(move |_: MouseEvent| on_pick_pair.emit(id));
                            html! {
                                <button
                                    type="button"
                                    key={id}
                                    class={matching_tile_classes(disabled, was_wrong, false)}
                                    data-matching-matched={disabled.then_some("")}
                                    disabled={disabled}
                                    onclick={on_pick}
                                >{matching_tile_indicator(disabled, false, was_wrong)}<span lang={if is_hanzi {"zh"} else {"en"}} class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "text-2xl", "sm:text-3xl", "font-semibold", "tracking-wide") } else { classes!("text-base") })}>{label}</span>
                                    {if is_hanzi && props.show_pinyin { html! {<span class="mt-1 block text-center text-sm text-muted">{&word.pinyin}</span>} } else { Html::default() }}</button>
                            }
                        })}
                    </div>
                </div>
                <p data-matching-progress="" class="sr-only" role="status" aria-live="polite">{format!("{} of {} pairs matched, {} incorrect attempts", interaction.matched.len(), question.words.len(), interaction.wrong_attempts)}</p>
                <p role="status" aria-live="polite" data-matching-feedback="" class="sr-only">
                    {interaction.pairing_error.as_deref().unwrap_or("")}
                </p>
                <ContinueExercise on_continue={on_continue.clone()} kind={ContinueExerciseKind::LocalQuiz} disabled={!all_matched} />
            </div>
        }
    }
}
