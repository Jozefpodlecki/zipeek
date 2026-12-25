use super::audio::AudioPreparation;
use super::playback::use_quiz_playback;
use super::state::QuizInteractionState;
use crate::dictionary::SenseBadges;
use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use zipeek_plugin_web::practice::feedback::*;
use zipeek_plugin_web::practice::review_slot::*;
use crate::settings::use_preferences_service;
use std::{collections::BTreeMap, rc::Rc};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_services::speech::PlaybackTicket;
use zipeek_exercises::local_quiz::QuizWord;
use zipeek_browser::local_speech::PreparedSpeechAudio;
use zipeek_core::practice::QuizModality;
use zipeek_exercises::local_quiz::QuizInteractionAction;
use zipeek_exercises::local_quiz::QuizRound;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::display::PlaybackWaveform;
use zipeek_ui::layout::*;

#[derive(Properties, PartialEq)]
pub struct MultipleChoiceProps {
    pub question: QuizRound,
    pub audio: AudioPreparation,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub autoplay_audio: bool,
    pub images: BTreeMap<i32, String>,
    pub on_retry_images: Callback<MouseEvent>,
    pub interaction: UseReducerHandle<QuizInteractionState>,
    pub on_continue: Callback<MouseEvent>,
}

#[function_component(MultipleChoice)]
pub fn multiple_choice(props: &MultipleChoiceProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let question = &props.question;
    let interaction = props.interaction.clone();
    let on_continue = props.on_continue.clone();
    let verdict = interaction
        .selected()
        .and_then(|id| question.grade(id).ok());
    let prompt = question.prompt_for(question.answer());
    let (prompt_kind, answer_kind) = question.format.modalities();
    let hanzi_prompt = prompt_kind == QuizModality::Hanzi;
    let audio_options = answer_kind == QuizModality::Audio;
    // Never expose the answer through an auxiliary pronunciation cue.
    let prompt_aids = hanzi_prompt && !matches!(answer_kind, QuizModality::Pinyin | QuizModality::Audio);
    let option_aids = answer_kind == QuizModality::Hanzi && !matches!(prompt_kind, QuizModality::Pinyin | QuizModality::Audio);
    let speech = use_speech_service();
    let ticket = use_mut_ref(|| None::<PlaybackTicket>);
    let pronunciation_failed = use_state_eq(|| false);
    let pronounce = {
        let speech = speech.clone();
        let ticket = ticket.clone();
        let failed = pronunciation_failed.clone();
        Callback::from(move |word: QuizWord| {
            if let Some(previous) = ticket.borrow_mut().take() {
                speech.cancel_pronunciation(previous);
            }
            let reading = (!word.pinyin.is_empty()).then_some(word.pinyin.as_str());
            match speech.inspect_pronunciation(&word.hanzi, reading) {
                Ok(playback) => {
                    let current = playback.ticket;
                    *ticket.borrow_mut() = Some(current);
                    failed.set(false);
                    let ticket = ticket.clone();
                    let failed = failed.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let result = playback.completed().await;
                        if *ticket.borrow() == Some(current) {
                            failed.set(result.is_err());
                        }
                    });
                }
                Err(error) => {
                    log::warn!("Quiz pronunciation failed: {error}");
                    failed.set(true);
                }
            }
        })
    };
    {
        let speech = speech.clone();
        let ticket = ticket.clone();
        let pronounce = pronounce.clone();
        let failed = pronunciation_failed.clone();
        use_effect_with((props.question.clone(), props.autoplay_audio && props.play_hanzi_audio && prompt_aids), move |(round, autoplay)| {
            failed.set(false);
            if *autoplay { pronounce.emit(round.answer().clone()); }
            move || {
                if let Some(previous) = ticket.borrow_mut().take() {
                    speech.cancel_pronunciation(previous);
                }
            }
        });
    }
    let decoded = use_reducer_eq(DecodedImages::default);
    let image_status = |id| {
        props
            .images
            .get(&id)
            .and_then(|url| decoded.0.get(&(id, url.clone())))
    };
    let all_images_ready = question
        .image_words()
        .iter()
        .all(|word| image_status(word.id) == Some(&VisualLoad::Ready));
    let image_failed = question
        .image_words()
        .iter()
        .any(|word| image_status(word.id) == Some(&VisualLoad::Failed));
    let playback = use_quiz_playback(props.question.clone());
    let active_audio = playback.state.active_id();
    let playback_progress = playback.state.progress();
    let playback_error = playback.state.failed();
    let play = &playback.play;
    let clips = props
        .audio
        .prepared_audio
        .as_ref()
        .and_then(|result| result.as_ref().ok());
    let grid = if matches!(question.words.len(), 3 | 6) {
        GridStyle::ThreeColumns
    } else {
        GridStyle::TwoColumns
    };
    let confirm = {
        let interaction = interaction.clone();
        Callback::from(move |_: MouseEvent| {
            interaction.dispatch(QuizInteractionAction::ConfirmChoice)
        })
    };
    let actions = if audio_options && verdict.is_none() {
        html! {
            <ExercisePrimaryAction
                label="Check"
                disabled={interaction.pending_choice().is_none() || !all_images_ready}
                on_activate={confirm}
            />
        }
    } else {
        Html::default()
    };
    html! {
        <div
            class="space-y-6"
            data-mcq-exercise=""
        >
            <div class="space-y-3 rounded-xl border border-line bg-raised/60 px-4 py-6 text-center sm:py-8">
                if prompt_kind == QuizModality::Audio {
                    if let Some(clip) = clips.and_then(|items| items.first()) {
                        {audio_button(question.answer_id, clip, "Play question", play, active_audio, playback_progress)}
                    }
                } else if prompt_kind == QuizModality::Image {
                    {image_card(question.answer_id, props.images.get(&question.answer_id), "Question illustration", &decoded)}
                } else {
                <div class="flex items-center justify-center gap-2">
                <p
                    lang={if hanzi_prompt {"zh"} else {"en"}}
                    class={classes!("font-semibold", "text-ink", if hanzi_prompt { classes!("font-[family-name:var(--hanzi-font)]", typography.prompt()) } else { classes!("text-2xl", "sm:text-3xl") })}
                    data-mcq-prompt=""
                >{prompt}</p>
                if prompt_aids && props.play_hanzi_audio {
                    {pronunciation_button(question.answer(), &pronounce)}
                }
                </div>
                if prompt_aids && props.show_pinyin && !question.answer().pinyin.is_empty() {
                    <p
                        class="text-lg text-muted"
                        data-mcq-pinyin=""
                    >{&question.answer().pinyin}</p>
                }
                }
                {if prompt_kind == QuizModality::Meaning {
                    html! {
                        <SenseBadges
                            codes={question.answer().parts_of_speech.clone()}
                            categories={question.answer().categories.clone()}
                        />
                    }
                } else { Html::default() }}
            </div>
            <div
                role="group"
                aria-label="Choose the correct answer"
                class={grid.class()}
            >
                {for question.words.iter().enumerate().map(|(index, word)| {
                    let id = word.id;
                    let is_selected = interaction.selected().or(interaction.pending_choice()) == Some(id);
                    let is_correct_answer = id == question.answer().id;
                    let interaction_for_click = interaction.clone();
                    let on_pick = Callback::from(move |_: MouseEvent| interaction_for_click.dispatch(if audio_options { QuizInteractionAction::PreviewChoice(id) } else { QuizInteractionAction::Select(id) }));
                    let appearance = AnswerState::for_choice(verdict, is_selected, is_correct_answer).class();
                    if audio_options {
                        html! {
                            <div
                                key={id}
                                class={classes!("min-w-0", "rounded-xl", "border-2", "p-3", "space-y-2", appearance)}
                            >
                                if let Some(clip) = clips.and_then(|items| items.get(index)) {
                                    {audio_button(id, clip, &format!("Play option {}", index + 1), play, active_audio, playback_progress)}
                                }
                                <Button
                                    variant={ButtonVariant::CompactSecondary}
                                    class="w-full"
                                    pressed={is_selected.to_string()}
                                    disabled={verdict.is_some() || !all_images_ready}
                                    on_click={on_pick}
                                    data={DataAttributes::default().with("data-mcq-correct", (verdict.is_some() && is_correct_answer).then_some("")).with("data-mcq-incorrect", (verdict == Some(false) && is_selected).then_some(""))}
                                >
                                    <span>{format!("Option {}", index + 1)}</span>
                                </Button>
                            </div>
                        }
                    } else { html! {
                        <div
                            key={id}
                            class="flex min-w-0 items-center gap-1"
                        >
                        <Button
                            class={classes!("min-h-20", "flex-1", "min-w-0", "rounded-xl", "border-2", "px-5", "py-4", "text-lg", "font-semibold", "transition-[border-color,background-color,box-shadow,transform]", "duration-200", "active:scale-[0.985]", "motion-reduce:transition-none", "focus-visible:outline-2", "focus-visible:outline-accent", appearance)}
                            pressed={is_selected.to_string()}
                            disabled={verdict.is_some() || !all_images_ready}
                            on_click={on_pick}
                            data={DataAttributes::default().with("data-mcq-correct", (verdict.is_some() && is_correct_answer).then_some("")).with("data-mcq-incorrect", (verdict == Some(false) && is_selected).then_some(""))}
                        >
                            if answer_kind == QuizModality::Image {
                                {image_card(id, props.images.get(&id), &format!("Option {} illustration", index + 1), &decoded)}
                            } else {
                                <span class={classes!("block", "text-center", if answer_kind == QuizModality::Hanzi { typography.tile() } else { Classes::new() })}>{question.option_for(word)}</span>
                            }
                            if option_aids && props.show_pinyin && !word.pinyin.is_empty() {
                                <span
                                    class="block text-sm text-muted"
                                    data-mcq-pinyin=""
                                >{&word.pinyin}</span>
                            }
                            {if answer_kind == QuizModality::Meaning {
                                html! {
                                    <SenseBadges
                                        codes={word.parts_of_speech.clone()}
                                        categories={word.categories.clone()}
                                    />
                                }
                            } else { Html::default() }}
                        </Button>
                        if option_aids && props.play_hanzi_audio {
                            {pronunciation_button(word, &pronounce)}
                        }
                        </div>
                    }}
                })}
            </div>
            if image_failed {
                <div class="space-y-2">
                    <p
                        role="alert"
                        class="text-sm text-muted"
                    >{"An illustration could not be loaded."}</p>
                    <Button
                        variant={ButtonVariant::CompactSecondary}
                        on_click={props.on_retry_images.clone()}
                    >
                        {"Retry images"}
                    </Button>
                </div>
            } else if !all_images_ready {
                <p
                    role="status"
                    class="text-sm text-muted"
                >{"Loading illustrations…"}</p>
            }
            if *pronunciation_failed {
                <p
                    role="status"
                    class="text-sm text-muted"
                >{"Pronunciation unavailable. Try again or continue."}</p>
            }
            if playback_error {
                <p
                    role="alert"
                    class="text-sm text-muted"
                >{"Playback failed. Try playing the clip again."}</p>
            }
            <ExerciseReviewSlot
                {actions}
                phase={ReviewPhase::from_reviewed(verdict.is_some())}
            >
            {if let Some(correct) = verdict {
                html! {
                    <ExerciseReview reserved=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue.clone()} kind={ContinueExerciseKind::LocalQuiz}>
                        <div
                            data-mcq-feedback=""
                            class="space-y-2"
                        >
                            if prompt_kind == QuizModality::Audio && props.show_pinyin {
                                <p
                                    class="text-sm text-muted"
                                    data-mcq-review-pinyin=""
                                >{&question.answer().pinyin}</p>
                            }
                            if !correct {
                                <p class="text-sm text-ink">{format!("Correct answer: {}", question.option_for(question.answer()))}</p>
                            }
                        </div>
                    </ExerciseReview>
                }
            } else { Html::default() }}
            </ExerciseReviewSlot>
        </div>
    }
}

fn pronunciation_button(word: &QuizWord, play: &Callback<QuizWord>) -> Html {
    let word = word.clone();
    html! {
        <IconButton
            label={format!("Listen to {}", word.hanzi)}
            title="Listen"
            variant={ButtonVariant::CompactIconOutline}
            icon={IconData::LUCIDE_VOLUME_2}
            width="18px"
            height="18px"
            data={DataAttributes::default().with("data-mcq-listen", "")}
            on_click={play.reform(move |_: MouseEvent| word.clone())}
        />
    }
}

fn audio_button(
    id: i32,
    clip: &PreparedSpeechAudio,
    label: &str,
    play: &Callback<(i32, PreparedSpeechAudio)>,
    active: Option<i32>,
    progress: f64,
) -> Html {
    let on_click = {
        let clip = clip.clone();
        play.reform(move |_: MouseEvent| (id, clip.clone()))
    };
    html! {
        <Button
            variant={ButtonVariant::CompactSecondary}
            class="w-full min-w-0"
            label={label.to_owned()}
            {on_click}
        >
            <PlaybackWaveform
                peaks={clip.peaks().to_vec()}
                progress={if active == Some(id) { progress } else { 0.0 }}
                duration_seconds={clip.duration_seconds()}
            />
        </Button>
    }
}

#[derive(Default, PartialEq, Eq)]
struct DecodedImages(BTreeMap<(i32, String), VisualLoad>);
impl Reducible for DecodedImages {
    type Action = (i32, String, VisualLoad);
    fn reduce(self: Rc<Self>, (id, url, status): Self::Action) -> Rc<Self> {
        let mut next = self.0.clone();
        next.insert((id, url), status);
        Rc::new(Self(next))
    }
}
fn image_card(
    id: i32,
    url: Option<&String>,
    alt: &str,
    decoded: &UseReducerHandle<DecodedImages>,
) -> Html {
    let status = {
        let decoded = decoded.clone();
        let url = url.cloned().unwrap_or_default();
        Callback::from(move |status| decoded.dispatch((id, url.clone(), status)))
    };
    html! {
        <div class="relative mx-auto aspect-square w-full max-w-48 overflow-hidden rounded-lg bg-raised">
            if let Some(url) = url {
                <VisualMedia
                    key={url.to_string()}
                    asset={VisualAsset { url: url.clone().into(), alt: alt.to_owned().into() }}
                    contain=true
                    on_status={status}
                />
            }
        </div>
    }
}
