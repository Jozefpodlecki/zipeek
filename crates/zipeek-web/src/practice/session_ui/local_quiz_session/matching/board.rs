use super::super::playback::QuizPlaybackState;
use super::MatchingProps;
use crate::dictionary::SenseBadges;
use crate::practice::session_ui::local_quiz_session::tile::*;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_browser::local_speech::PreparedSpeechAudio;
use zipeek_core::seeded_random::SeededRandom;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_plugin_web::practice::feedback::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::display::PlaybackWaveform;
use zipeek_ui::layout::{PolygonMesh, PolygonTile};

#[derive(Properties, PartialEq)]
pub struct MatchingBoardProps {
    pub matching: MatchingProps,
    pub playback: QuizPlaybackState,
    pub on_play: Callback<(i32, PreparedSpeechAudio)>,
}

#[function_component(MatchingBoard)]
pub fn matching_board(board: &MatchingBoardProps) -> Html {
    let cap_preferences = use_preferences_service();
    let cap_speech = use_speech_service();
    let typography = cap_preferences.exercise_typography();
    let speech = cap_speech.clone();
    let props = &board.matching;
    let question = &props.question;
    let interaction = props.interaction.clone();
    let prepared_audio = props.audio.prepared_audio.clone();
    let on_pick_pair = props.on_pick_pair.clone();
    let on_pick_prompt = props.on_pick_prompt.clone();
    let on_continue = props.on_continue.clone();
    let active_audio = board.playback.active_id();
    let playback_progress = board.playback.progress();
    let audio_mode = matches!(props.quiz_format.as_str(), "audio-hanzi" | "audio-meaning");
    let audio_hanzi = props.quiz_format == "audio-hanzi";
    let pronunciation_safe = props.quiz_format == "hanzi-eng";
    let reverse = props.reverse_matching && !audio_mode;
    let all_matched = interaction.matched().len() == question.words.len();
    let answer_order = if audio_mode {
        let offset = if question.words.len() > 1 {
            1 + (props.seed as usize % (question.words.len() - 1))
        } else {
            0
        };
        question
            .words
            .iter()
            .enumerate()
            .cycle()
            .skip(offset)
            .take(question.words.len())
            .collect::<Vec<_>>()
    } else {
        let mut answers = question.words.iter().enumerate().collect::<Vec<_>>();
        let mut rng = SeededRandom::new(props.seed ^ 0x9e3779b97f4a7c15);
        rng.shuffle(&mut answers);
        answers
    };
    let mesh = PolygonMesh::new(question.words.len(), props.seed);
    let layout = super::layout::use_matching_layout((
        question.clone(),
        props.seed,
        props.quiz_format.clone(),
        props.reverse_matching,
        props.show_pinyin,
    ));
    let first_label = if reverse { "Answers" } else { "Prompts" };
    let second_label = if reverse { "Prompts" } else { "Answers" };
    html! {
        <div class="space-y-4">
            <p
                role="status"
                aria-live="polite"
                data-matching-selection=""
                class="sr-only"
            >
                {if all_matched { "All pairs matched".to_owned() } else if interaction.selected().is_some() { "Choose the matching answer.".to_owned() } else if interaction.selected_right().is_some() { "Choose the matching prompt.".to_owned() } else { "Choose either column to begin".to_owned() }}
            </p>
            <div
                ref={layout}
                data-matching-board=""
                class="polygon-board grid grid-cols-2 gap-0"
                style={format!("grid-template-rows: repeat({}, minmax(var(--polygon-row-height, 6rem), 1fr));", question.words.len())}
            >
                <div
                    role="group"
                    aria-label={first_label}
                    class="grid min-w-0 grid-rows-subgrid gap-0"
                    style={format!("grid-row: span {};", question.words.len())}
                >
                    {for question.words.iter().enumerate().map(|(pair_index, word)| {
                        let id = word.id;
                        let is_selected = interaction.selected() == Some(id);
                        let on_pick_prompt = on_pick_prompt.clone();
                        let on_play = board.on_play.clone();

                        let disabled = interaction.matched().contains(&id);
                        let was_wrong = interaction.last_incorrect().is_some_and(|(left, _)| left == id);
                        let is_hanzi = match props.quiz_format.as_str() {
                            "hanzi-eng" => !reverse,
                            "pinyin-hanzi" => reverse,
                            _ => false,
                        };
                        let playable = if audio_mode {
                            question.words.iter().position(|word| word.id == id)
                                .and_then(|index| prepared_audio.as_ref().and_then(|value| value.as_ref().ok()).and_then(|items| items.get(index))).map(Clone::clone)
                        } else { None };
                        let play_hanzi_audio = props.play_hanzi_audio && pronunciation_safe && is_hanzi && !audio_mode;
                        let hanzi = word.hanzi.clone();
                        let reading = word.pinyin.clone();
                        let speech = speech.clone();
                        let on_pick = Callback::from(move |_: MouseEvent| {
                            if disabled {
                                return;
                            }
                            on_pick_prompt.emit(id);
                            if play_hanzi_audio {
                                let result = if reading.is_empty() {
                                    speech.speak_mandarin(&hanzi)
                                } else {
                                    speech.speak_mandarin_with_reading(&hanzi, &reading)
                                };
                                if let Err(error) = result {
                                    log::warn!("Matching Hanzi playback failed: {error}");
                                }
                            }
                            if let Some(audio) = playable.clone() {
                                on_play.emit((id, audio));
                            }
                        });
                        html! {
                            <PolygonTile
                                key={id}
                                geometry={mesh.tile(pair_index, 0)}
                            >
                            <Button
                                class={matching_tile_classes(disabled, was_wrong, is_selected, pair_index)}
                                pressed={is_selected.to_string()}
                                label={if audio_mode { format!("Play audio prompt {} and select it", question.words.iter().position(|item| item.id == id).unwrap_or(0) + 1) } else { (if reverse {question.option_for(word)} else {question.prompt_for(word)}).to_owned() }}
                                disabled={disabled}
                                on_click={on_pick}
                                data={DataAttributes::default().with("data-matching-word-id", id.to_string()).with("data-matching-side", "prompt").with("data-matching-selected", is_selected.then_some("")).with("data-matching-matched", disabled.then_some(""))}
                            >
                                <div class="polygon-tile-content">
                                {matching_tile_indicator(disabled, is_selected, was_wrong)}
                                {if audio_mode {
                                    let index = question.words.iter().position(|item| item.id == id).unwrap_or(0);
                                    let audio = prepared_audio.as_ref().and_then(|value| value.as_ref().ok()).and_then(|items| items.get(index)).cloned();
                                    if let Some(audio) = audio {
                                        let progress = if active_audio == Some(id) { playback_progress } else { 0.0 };
                                        html! {
                                            <PlaybackWaveform
                                                peaks={audio.peaks().to_vec()}
                                                progress={progress}
                                                duration_seconds={audio.duration_seconds()}
                                            />
                                        }
                                    } else { Html::default() }
                                } else {
                                    let text = if reverse { question.option_for(word) } else { question.prompt_for(word) };
                                    html! {<>
                                        <span
                                            lang={if is_hanzi {"zh"} else {"en"}}
                                            class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "font-semibold", typography.tile()) } else { classes!("text-base") })}
                                        >{text}</span>
                                        {if matches!((props.quiz_format.as_str(), reverse), ("hanzi-eng", true) | ("eng-pinyin", false)) { html! {
                                            <SenseBadges
                                                codes={word.parts_of_speech.clone()}
                                                categories={word.categories.clone()}
                                            />
                                        } } else { Html::default() }}
                                        {if is_hanzi && pronunciation_safe && props.show_pinyin { html! {
                                            <span class="mt-1 block text-center text-sm text-muted">
                                                {&word.pinyin}
                                            </span>
                                        } } else { Html::default() }}
                                    </>}
                                }}
                                </div>
                            </Button>
                            </PolygonTile>
                        }
                    })}
                </div>
                <div
                    role="group"
                    aria-label={second_label}
                    class="grid min-w-0 grid-rows-subgrid gap-0"
                    style={format!("grid-row: span {};", question.words.len())}
                >
                    {for answer_order.into_iter().enumerate().map(|(row, (pair_index, word))| {
                        let id = word.id;
                        let label = if reverse {
                            question.prompt_for(word)
                        } else {
                            question.option_for(word)
                        }.to_owned();
                        let disabled = interaction.matched().contains(&id);
                        let is_selected = interaction.selected_right() == Some(id);
                        let was_wrong = interaction.last_incorrect().is_some_and(|(_, right)| right == id);
                        let is_hanzi = if audio_mode { audio_hanzi } else { match props.quiz_format.as_str() {
                            "hanzi-eng" => reverse,
                            "pinyin-hanzi" => !reverse,
                            _ => false,
                        }};
                        let on_pick_pair = on_pick_pair.clone();
                        let play_hanzi_audio = props.play_hanzi_audio && pronunciation_safe && is_hanzi;
                        let hanzi = word.hanzi.clone();
                        let reading = word.pinyin.clone();
                        let speech = speech.clone();
                        let on_pick = Callback::from(move |_: MouseEvent| {
                            if disabled {
                                return;
                            }
                            on_pick_pair.emit(id);
                            if play_hanzi_audio {
                                let result = if reading.is_empty() {
                                    speech.speak_mandarin(&hanzi)
                                } else {
                                    speech.speak_mandarin_with_reading(&hanzi, &reading)
                                };
                                if let Err(error) = result {
                                    log::warn!("Matching Hanzi playback failed: {error}");
                                }
                            }
                        });
                        html! {
                            <PolygonTile
                                key={id}
                                geometry={mesh.tile(row, 1)}
                            >
                            <Button
                                class={matching_tile_classes(disabled, was_wrong, is_selected, pair_index)}
                                pressed={is_selected.to_string()}
                                disabled={disabled}
                                on_click={on_pick}
                                data={DataAttributes::default().with("data-matching-word-id", id.to_string()).with("data-matching-side", "answer").with("data-matching-selected", is_selected.then_some("")).with("data-matching-matched", disabled.then_some(""))}
                            ><div class="polygon-tile-content">{matching_tile_indicator(disabled, is_selected, was_wrong)}<span lang={if is_hanzi {"zh"} else {"en"}} class={classes!("block", "text-center", "leading-snug", if is_hanzi { classes!("font-[family-name:var(--hanzi-font)]", "font-semibold", typography.tile()) } else { classes!("text-base") })}>{label}</span>
                                {if matches!((props.quiz_format.as_str(), reverse), ("hanzi-eng", false) | ("eng-pinyin", true) | ("audio-meaning", false)) { html! {
                                    <SenseBadges
                                        codes={word.parts_of_speech.clone()}
                                        categories={word.categories.clone()}
                                    />
                                } } else { Html::default() }}
                                {if is_hanzi && pronunciation_safe && props.show_pinyin { html! {
                                    <span class="mt-1 block text-center text-sm text-muted">
                                        {&word.pinyin}
                                    </span>
                                } } else { Html::default() }}</div></Button>
                            </PolygonTile>
                        }
                    })}
                </div>
            </div>
            <p
                data-matching-progress=""
                class="sr-only"
                role="status"
                aria-live="polite"
            >{format!("{} of {} pairs matched, {} incorrect attempts", interaction.matched().len(), question.words.len(), interaction.wrong_attempts())}</p>
            <p
                role="status"
                aria-live="polite"
                data-matching-feedback=""
                class="sr-only"
            >
                {interaction.pairing_error().unwrap_or("")}
            </p>
            if board.playback.failed() {
                <p
                    role="alert"
                    class="text-sm text-muted"
                >{"Playback failed. Try playing the clip again."}</p>
            }
            <ContinueExercise
                on_continue={on_continue.clone()}
                kind={ContinueExerciseKind::LocalQuiz}
                disabled={!all_matched}
            />
        </div>
    }
}
