use crate::practice::session_ui::review_slot::{ExerciseReviewSlot, ReviewPhase};
use zipeek_ui::layout::{GridStyle, VisualAsset, VisualLoad, VisualMedia};
use std::{collections::BTreeMap, rc::Rc};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{Button, ButtonVariant};
use zipeek_ui::display::PlaybackWaveform;
use super::audio::AudioPreparation;
use zipeek_browser::local_speech::{self, MatchingAudio};
use wasm_bindgen_futures::spawn_local;
use gloo::timers::callback::Interval;
use super::state::QuizInteractionState;
use zipeek_exercises::local_quiz::QuizInteractionAction;
use crate::dictionary::SenseBadges;
use crate::practice::session_ui::feedback::ContinueExerciseKind;
use crate::practice::session_ui::feedback::{ExerciseReview, ExercisePrimaryAction};
use crate::practice::session_ui::feedback::{AnswerState, FeedbackVerdict};
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_core::practice::QuizModality;
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Properties, PartialEq)]
pub struct MultipleChoiceProps {
    pub question: QuizRound,
    pub audio: AudioPreparation,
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
    let verdict = interaction.selected().and_then(|id| question.grade(id).ok());
    let prompt = question.prompt_for(question.answer());
    let (prompt_kind, answer_kind) = question.format.modalities();
    let hanzi_prompt = prompt_kind == QuizModality::Hanzi;
    let audio_options = answer_kind == QuizModality::Audio;
    let decoded = use_reducer_eq(DecodedImages::default);
    let all_images_ready = question.image_words().iter().all(|word| decoded.0.get(&word.id) == Some(&VisualLoad::Ready));
    let image_failed = decoded.0.values().any(|status| *status == VisualLoad::Failed);
    let active_audio = use_state(|| None::<i32>);
    let playback_progress = use_state_eq(|| 0.0_f64);
    {
        let playback_progress = playback_progress.clone();
        use_effect_with(*active_audio, move |active| {
            let interval = active.map(|_| Interval::new(60, move || {
                if let Some(fraction) = local_speech::playback_progress() {
                    playback_progress.set(fraction.clamp(0.0, 1.0));
                }
            }));
            move || drop(interval)
        });
    }
    let playback_error = use_state_eq(|| None::<String>);
    let scope = crate::shared::request_lifecycle::use_request_scope();
    let play = {
        let active_audio = active_audio.clone();
        let playback_progress = playback_progress.clone();
        let playback_error = playback_error.clone();
        Callback::from(move |(id, audio): (i32, MatchingAudio)| {
            let ticket = scope.begin();
            playback_error.set(None);
            active_audio.set(Some(id));
            playback_progress.set(0.0);
            let playback_error = playback_error.clone();
            spawn_local(async move {
                let result = local_speech::play_matching_audio(&audio).await;
                if ticket.is_current() && result.is_err() {
                    playback_error.set(Some("Playback failed. Try playing the clip again.".to_owned()));
                }
            });
        })
    };
    let clips = props.audio.prepared_audio.as_ref().and_then(|result| result.as_ref().ok());
    let grid = if matches!(question.words.len(), 3 | 6) { GridStyle::ThreeColumns } else { GridStyle::TwoColumns };
    let confirm = {
        let interaction = interaction.clone();
        Callback::from(move |_: MouseEvent| interaction.dispatch(QuizInteractionAction::ConfirmChoice))
    };
    let actions = if audio_options && verdict.is_none() {
        html! { <ExercisePrimaryAction label="Check" disabled={interaction.pending_choice().is_none() || !all_images_ready} on_activate={confirm} /> }
    } else { Html::default() };
    html! {
        <div class="space-y-6" data-mcq-exercise="">
            <div class="space-y-3 rounded-xl border border-line bg-raised/60 px-4 py-6 text-center sm:py-8">
                if prompt_kind == QuizModality::Audio {
                    if let Some(clip) = clips.and_then(|items| items.first()) {
                        {audio_button(question.answer_id, clip, "Play question", &play, *active_audio, *playback_progress)}
                    }
                } else if prompt_kind == QuizModality::Image {
                    {image_card(question.answer_id, props.images.get(&question.answer_id), "Question illustration", &decoded)}
                } else {
                <p lang={if hanzi_prompt {"zh"} else {"en"}}
                    class={classes!("font-semibold", "text-ink", if hanzi_prompt { classes!("font-[family-name:var(--hanzi-font)]", typography.prompt()) } else { classes!("text-2xl", "sm:text-3xl") })}
                    data-mcq-prompt="">{prompt}</p>
                }
                {if prompt_kind == QuizModality::Meaning {
                    html! { <SenseBadges codes={question.answer().parts_of_speech.clone()} categories={question.answer().categories.clone()} /> }
                } else { Html::default() }}
            </div>
            <div role="group" aria-label="Choose the correct answer" class={grid.class()}>
                {for question.words.iter().enumerate().map(|(index, word)| {
                    let id = word.id;
                    let is_selected = interaction.selected().or(interaction.pending_choice()) == Some(id);
                    let is_correct_answer = id == question.answer().id;
                    let interaction_for_click = interaction.clone();
                    let on_pick = Callback::from(move |_: MouseEvent| interaction_for_click.dispatch(if audio_options { QuizInteractionAction::PreviewChoice(id) } else { QuizInteractionAction::Select(id) }));
                    let appearance = AnswerState::for_choice(verdict, is_selected, is_correct_answer).class();
                    if audio_options {
                        html! {
                            <div key={id} class={classes!("min-w-0", "rounded-xl", "border-2", "p-3", "space-y-2", appearance)}>
                                if let Some(clip) = clips.and_then(|items| items.get(index)) {
                                    {audio_button(id, clip, &format!("Play option {}", index + 1), &play, *active_audio, *playback_progress)}
                                }
                                <Button variant={ButtonVariant::CompactSecondary} class="w-full" pressed={is_selected.to_string()} disabled={verdict.is_some() || !all_images_ready} on_click={on_pick}
                                    data={DataAttributes::default().with("data-mcq-correct", (verdict.is_some() && is_correct_answer).then_some("")).with("data-mcq-incorrect", (verdict == Some(false) && is_selected).then_some(""))}>
                                    <span>{format!("Option {}", index + 1)}</span>
                                </Button>
                            </div>
                        }
                    } else { html! {
                        <Button key={id} class={classes!("min-h-20", "rounded-xl", "border-2", "px-5", "py-4", "text-lg", "font-semibold", "transition-[border-color,background-color,box-shadow,transform]", "duration-200", "active:scale-[0.985]", "motion-reduce:transition-none", "focus-visible:outline-2", "focus-visible:outline-accent", appearance)} pressed={is_selected.to_string()} disabled={verdict.is_some() || !all_images_ready} on_click={on_pick} data={DataAttributes::default().with("data-mcq-correct", (verdict.is_some() && is_correct_answer).then_some("")).with("data-mcq-incorrect", (verdict == Some(false) && is_selected).then_some(""))}>
                            if answer_kind == QuizModality::Image {
                                {image_card(id, props.images.get(&id), &format!("Option {} illustration", index + 1), &decoded)}
                            } else {
                                <span class={classes!("block", "text-center", if answer_kind == QuizModality::Hanzi { typography.tile() } else { Classes::new() })}>{question.option_for(word)}</span>
                            }
                            {if answer_kind == QuizModality::Meaning {
                                html! { <SenseBadges codes={word.parts_of_speech.clone()} categories={word.categories.clone()} /> }
                            } else { Html::default() }}
                        </Button>
                    }}
                })}
            </div>
            if image_failed {
                <div class="space-y-2"><p role="alert" class="text-sm text-muted">{"An illustration could not be loaded."}</p><Button variant={ButtonVariant::CompactSecondary} on_click={props.on_retry_images.clone()}>{"Retry images"}</Button></div>
            } else if !all_images_ready {
                <p role="status" class="text-sm text-muted">{"Loading illustrations…"}</p>
            }
            if let Some(error) = playback_error.as_ref() {
                <p role="alert" class="text-sm text-muted">{error}</p>
            }
            <ExerciseReviewSlot {actions} phase={ReviewPhase::from_reviewed(verdict.is_some())}>
            {if let Some(correct) = verdict {
                html! {
                    <ExerciseReview reserved=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue.clone()} kind={ContinueExerciseKind::LocalQuiz}>
                        <div data-mcq-feedback="" class="space-y-2">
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

fn audio_button(id: i32, clip: &MatchingAudio, label: &str, play: &Callback<(i32, MatchingAudio)>, active: Option<i32>, progress: f64) -> Html {
    let on_click = {
        let clip = clip.clone();
        play.reform(move |_: MouseEvent| (id, clip.clone()))
    };
    html! {
        <Button variant={ButtonVariant::CompactSecondary} class="w-full min-w-0" label={label.to_owned()} {on_click}>
            <PlaybackWaveform peaks={clip.peaks.clone()} progress={if active == Some(id) { progress } else { 0.0 }} duration_seconds={clip.duration_seconds} />
        </Button>
    }
}

#[derive(Default, PartialEq, Eq)]
struct DecodedImages(BTreeMap<i32, VisualLoad>);
impl Reducible for DecodedImages {
    type Action = (i32, VisualLoad);
    fn reduce(self: Rc<Self>, (id, status): Self::Action) -> Rc<Self> {
        let mut next = self.0.clone();
        next.insert(id, status);
        Rc::new(Self(next))
    }
}
fn image_card(id: i32, url: Option<&String>, alt: &str, decoded: &UseReducerHandle<DecodedImages>) -> Html {
    let status = { let decoded = decoded.clone(); Callback::from(move |status| decoded.dispatch((id, status))) };
    html! { <div class="relative mx-auto aspect-square w-full max-w-48 overflow-hidden rounded-lg bg-raised">
        if let Some(url) = url {
            <VisualMedia key={url.to_string()} asset={VisualAsset { url: url.clone().into(), alt: alt.to_owned().into() }} contain=true on_status={status} />
        }
    </div> }
}
