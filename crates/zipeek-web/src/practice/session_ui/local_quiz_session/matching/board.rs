use super::{MatchingProps, waveform::MatchingWaveform};
use crate::dictionary::SenseBadges;
use crate::practice::session_ui::feedback::ContinueExercise;
use crate::practice::session_ui::feedback::ContinueExerciseKind;
use crate::practice::session_ui::local_quiz_session::tile::matching_tile_classes;
use crate::practice::session_ui::local_quiz_session::tile::matching_tile_indicator;
use crate::settings::use_preferences_service;
use crate::speech::use_speech_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech;

#[derive(Properties, PartialEq)]
pub struct MatchingBoardProps {
    pub matching: MatchingProps,
    pub active_audio: UseStateHandle<Option<i32>>,
    pub playback_progress: UseStateHandle<f64>,
}

#[function_component(MatchingBoard)]
pub fn matching_board(board: &MatchingBoardProps) -> Html {
    let cap_preferences = use_preferences_service();
    let cap_speech = use_speech_service();
    let typography = cap_preferences.read().exercise_typography();
    let speech = cap_speech.clone();
    let props = &board.matching;
    let question = &props.question;
    let interaction = props.interaction.clone();
    let prepared_audio = props.audio.prepared_audio.clone();
    let on_pick_pair = props.on_pick_pair.clone();
    let on_pick_prompt = props.on_pick_prompt.clone();
    let on_continue = props.on_continue.clone();
    let active_audio = board.active_audio.clone();
    let playback_progress = board.playback_progress.clone();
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
        let mut answers = question.words.iter().collect::<Vec<_>>();
        let mut rng = zipeek_core::seeded_random::SeededRandom::new(props.seed ^ 0x9e3779b97f4a7c15);
        rng.shuffle(&mut answers);
        answers
    };
    let first_label = if reverse { "Answers" } else { "Prompts" };
    let second_label = if reverse { "Prompts" } else { "Answers" };
    html! {
        <div class="space-y-4">
            <p role="status" aria-live="polite" data-matching-selection="" class="sr-only">
                {if all_matched { "All pairs matched".to_owned() } else if interaction.selected.is_some() { "Choose the matching answer.".to_owned() } else if interaction.selected_right.is_some() { "Choose the matching prompt.".to_owned() } else { "Choose either column to begin".to_owned() }}
            </p>
            <div data-matching-board="" class="grid grid-cols-2 gap-x-2 gap-y-2 sm:gap-x-4" style={format!("grid-template-rows: repeat({}, minmax(5rem, auto));", question.words.len())}>
                <div role="group" aria-label={first_label} class="grid min-w-0 grid-rows-subgrid gap-2" style={format!("grid-row: span {};", question.words.len())}>
                    {for question.words.iter().map(|word| {
                        let id = word.id;
                        let is_selected = interaction.selected == Some(id);
                        let on_pick_prompt = on_pick_prompt.clone();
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
                        let play_hanzi_audio = props.play_hanzi_audio && is_hanzi && !audio_mode;
                        let hanzi = word.hanzi.clone();
                        let speech = speech.clone();
                        let on_pick = Callback::from(move |_: MouseEvent| {
                            if !disabled {
                                on_pick_prompt.emit(id);
                            }
                            if play_hanzi_audio {
                                if let Err(error) = speech.speak_mandarin(&hanzi) {
                                    log::warn!("Matching Hanzi playback failed: {error}");
                                }
                            }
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
                                disabled={disabled && !play_hanzi_audio}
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
                                        <span lang={if is_hanzi {"zh"} else {"en"}} class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "font-semibold", typography.tile()) } else { classes!("text-base") })}>{text}</span>
                                        {if matches!((props.quiz_format.as_str(), reverse), ("hanzi-eng", true) | ("eng-pinyin", false)) { html! { <SenseBadges codes={word.parts_of_speech.clone()} categories={word.categories.clone()} /> } } else { Html::default() }}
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
                        let is_selected = interaction.selected_right == Some(id);
                        let was_wrong = interaction.last_incorrect.is_some_and(|(_, right)| right == id);
                        let is_hanzi = if audio_mode { audio_hanzi } else { match props.quiz_format.as_str() {
                            "hanzi-eng" => reverse,
                            "pinyin-hanzi" => !reverse,
                            _ => false,
                        }};
                        let on_pick_pair = on_pick_pair.clone();
                        let play_hanzi_audio = props.play_hanzi_audio && is_hanzi;
                        let hanzi = word.hanzi.clone();
                        let speech = speech.clone();
                        let on_pick = Callback::from(move |_: MouseEvent| {
                            if !disabled {
                                on_pick_pair.emit(id);
                            }
                            if play_hanzi_audio {
                                if let Err(error) = speech.speak_mandarin(&hanzi) {
                                    log::warn!("Matching Hanzi playback failed: {error}");
                                }
                            }
                        });
                        html! {
                            <button
                                type="button"
                                key={id}
                                class={matching_tile_classes(disabled, was_wrong, is_selected)}
                                data-matching-selected={is_selected.then_some("")}
                                aria-pressed={is_selected.to_string()}
                                data-matching-matched={disabled.then_some("")}
                                disabled={disabled && !play_hanzi_audio}
                                onclick={on_pick}
                            >{matching_tile_indicator(disabled, is_selected, was_wrong)}<span lang={if is_hanzi {"zh"} else {"en"}} class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "font-semibold", typography.tile()) } else { classes!("text-base") })}>{label}</span>
                                {if matches!((props.quiz_format.as_str(), reverse), ("hanzi-eng", false) | ("eng-pinyin", true) | ("audio-meaning", false)) { html! { <SenseBadges codes={word.parts_of_speech.clone()} categories={word.categories.clone()} /> } } else { Html::default() }}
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
