use zipeek_plugin_web::practice::review_slot::*;
use crate::settings::use_preferences_service;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use std::ops::Deref;
use std::rc::Rc;
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_exercises::authored::*;
use zipeek_ui::button::IconButton;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::{audio_dictation, fill_blank};

use zipeek_plugin_web::practice::feedback::*;
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use crate::shared::ui::ChineseInputMode;
use crate::shared::ui::ChineseTextInput;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

#[derive(Properties, PartialEq)]
pub struct AuthoredExerciseProps {
    pub mode: AuthoredExerciseMode,
    pub options: AuthoredOptions,
    pub seed: u64,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct AuthoredAnswer(AuthoredState);

impl Deref for AuthoredAnswer {
    type Target = AuthoredState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for AuthoredAnswer {
    type Action = AuthoredAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        next.0.apply(action);
        Rc::new(next)
    }
}

#[function_component(AuthoredExercise)]
pub fn authored_exercise(props: &AuthoredExerciseProps) -> Html {
    let cap_preferences = use_preferences_service();
    let cap_speech = use_speech_service();
    let typography = cap_preferences.exercise_typography();
    let answer = use_reducer(AuthoredAnswer::default);
    {
        let answer = answer.clone();
        use_effect_with((props.mode, props.seed), move |_| {
            answer.dispatch(AuthoredAction::Reset)
        });
    }
    let cloze = fill_blank::select_prompt(props.seed, props.options.cloze_grammar);
    let dictation = &audio_dictation::PROMPTS[props.seed as usize % audio_dictation::PROMPTS.len()];
    let is_dictation = props.mode == AuthoredExerciseMode::AudioDictation;
    let use_tiles = !is_dictation && props.options.cloze_uses_tiles(props.seed);
    let is_correct = props.mode.grade(props.options, props.seed, &answer.input);
    let on_input = {
        let answer = answer.clone();
        Callback::from(move |value: String| {
            answer.dispatch(AuthoredAction::Edit(value));
        })
    };
    let on_composition = {
        let answer = answer.clone();
        Callback::from(move |composing: bool| {
            answer.dispatch(AuthoredAction::Composition(composing));
        })
    };
    let on_check = {
        let answer = answer.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            answer.dispatch(AuthoredAction::Check {
                requires_playback: is_dictation,
            });
        })
    };
    let playback_allowed = answer.playback_allowed(props.options.dictation_replays);
    let on_play = {
        let speech = cap_speech.clone();
        let answer = answer.clone();
        let transcript = dictation.transcript.to_owned();
        Callback::from(move |_: MouseEvent| {
            if !playback_allowed || answer.checked {
                return;
            }
            match speech.speak_mandarin(&transcript) {
                Ok(()) => answer.dispatch(AuthoredAction::PlaybackSucceeded),
                Err(error) => answer.dispatch(AuthoredAction::PlaybackFailed(format!(
                    "Mandarin audio unavailable: {error:?}"
                ))),
            }
        })
    };
    let on_continue = {
        let completed = props.on_completed.clone();
        let assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(assessed) = &assessed {
                assessed.emit(AuthoredState::assessment(is_correct));
            } else {
                completed.emit(());
            }
        })
    };
    html! {
        <div
            class="w-full"
            data-practice-authored-exercise=""
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise(if is_dictation { "audio-dictation" } else { "fill-blank" })}
                instruction={if is_dictation { "Listen and type the Chinese sentence" } else { "Complete the missing Chinese word" }}
            >
            <p class={Typography::BodyMuted.class()}>
                {"Author-provided practice examples. Feedback here does not award learning mastery."}
            </p>
            {
                if is_dictation {
                    html! {
                        <div class="space-y-3">
                            <p>{"Listen and type the Mandarin sentence in Chinese characters. No transcript is shown until you check."}</p>
                            <IconButton
                                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                                title="Play Mandarin audio"
                                label="Play Mandarin audio"
                                on_click={on_play}
                                disabled={!playback_allowed || answer.checked}
                                icon={IconData::LUCIDE_VOLUME_2}
                                width="20"
                                height="20"
                            />
                            {if !answer.audio_error.is_empty() {
                                html! {
                                    <p
                                        role="alert"
                                        class="text-sm text-danger"
                                    >
                                        {answer.audio_error.clone()}
                                    </p>
                                }
                            } else { Html::default() }}
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-3">
                            if props.options.cloze_meaning { <p class="text-muted">{cloze.meaning_cue}</p> }
                            <p
                                lang="zh-CN"
                                class={classes!("font-semibold", typography.prompt())}
                            >
                                {cloze.sentence_before}{" ____ "}{cloze.sentence_after}
                            </p>
                        </div>
                    }
                }
            }
            <form
                onsubmit={on_check}
                class="space-y-3"
            >
                if use_tiles {
                    <div
                        class={FlowStyle::WrappingRow.class()}
                        role="group"
                        aria-label="Missing word choices"
                    >
                    {for fill_blank::choices(cloze, props.seed).into_iter().map(|word| {
                        let choose = on_input.reform(move |_: MouseEvent| word.to_owned());
                        html! {
                            <button
                                key={word}
                                type="button"
                                onclick={choose}
                                disabled={answer.checked}
                                aria-pressed={(answer.input == word).to_string()}
                                class={classes!("rounded-lg", "border", "border-line", "bg-raised", "px-4", "py-2", "aria-pressed:border-accent", "aria-pressed:bg-accent-soft", "disabled:opacity-60", typography.tile())}
                                lang="zh-Hans"
                            >
                                {word}
                            </button>
                        }
                    })}
                    </div>
                } else {
                <label
                    class="block font-medium"
                    for="authored-hanzi-response"
                >
                    {if is_dictation { "Your Hanzi transcription" } else { "Missing Chinese word" }}
                </label>
                <ChineseTextInput
                    id="authored-hanzi-response"
                    aria_label={if is_dictation { "Your Hanzi transcription" } else { "Missing Chinese word" }}
                    mode={ChineseInputMode::Hanzi}
                    class={typography.tile()}
                    value={answer.input.clone()}
                    on_change={on_input}
                    on_composition={Some(on_composition)}
                    disabled={answer.checked}
                /> }
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(answer.checked)}
                    actions={if answer.checked { Html::default() } else { html! { <ExerciseSubmitAction label="Check answer"
                            disabled={!answer.can_check(is_dictation)} /> } } }
                >
                    if answer.checked {
                        <ExerciseReview reserved=true verdict={if is_correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue}>
                        <p
                            lang="zh-CN"
                            class={typography.tile()}
                        >
                            {if is_dictation { dictation.transcript.to_owned() } else {
                                format!("{}{}{}", cloze.sentence_before, cloze.accepted_hanzi[0], cloze.sentence_after)
                            }}
                        </p>
                        <p class={Typography::BodyMuted.class()}>
                            {if is_dictation { dictation.meaning } else { cloze.explanation }}
                        </p>
                    </ExerciseReview>
                    }
                </ExerciseReviewSlot>
            </form>
            </ExerciseSurface>
        </div>
    }
}
