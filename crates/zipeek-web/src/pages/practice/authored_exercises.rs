use std::rc::Rc;

use super::feedback::{ExerciseReview, ExerciseSubmitAction, FeedbackVerdict};
use super::instruction::InstructionIcon;
use super::surface::ExerciseSurface;
use yew::prelude::*;
use zipeek_exercises::{audio_dictation, fill_blank};

use crate::{
    hooks::use_app_environment,
    services::{
        practice_audio,
        practice_session_store::{ExerciseAssessment, ExerciseVerdict},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthoredExerciseMode {
    FillBlank,
    AudioDictation,
}

#[derive(Properties, PartialEq)]
pub struct AuthoredExerciseProps {
    pub mode: AuthoredExerciseMode,
    pub seed: u64,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct AuthoredAnswer {
    input: String,
    checked: bool,
    composing: bool,
    played: bool,
    audio_error: String,
}

enum AuthoredAction {
    Reset,
    Edit(String, bool),
    Check { requires_playback: bool },
    PlaybackSucceeded,
    PlaybackFailed(String),
}

impl Reducible for AuthoredAnswer {
    type Action = AuthoredAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            AuthoredAction::Reset => next = Self::default(),
            AuthoredAction::Edit(value, composing) if !next.checked => {
                next.input = value;
                next.composing = composing;
            }
            AuthoredAction::Check { requires_playback }
                if !next.checked
                    && !next.composing
                    && !next.input.trim().is_empty()
                    && (!requires_playback || next.played) =>
            {
                next.checked = true
            }
            AuthoredAction::PlaybackSucceeded => {
                next.played = true;
                next.audio_error.clear();
            }
            AuthoredAction::PlaybackFailed(message) => next.audio_error = message,
            _ => {}
        }
        Rc::new(next)
    }
}

#[function_component(AuthoredExercise)]
pub fn authored_exercise(props: &AuthoredExerciseProps) -> Html {
    let environment = use_app_environment();
    let answer = use_reducer(AuthoredAnswer::default);
    {
        let answer = answer.clone();
        use_effect_with((props.mode, props.seed), move |_| {
            answer.dispatch(AuthoredAction::Reset)
        });
    }
    let cloze = &fill_blank::PROMPTS[props.seed as usize % fill_blank::PROMPTS.len()];
    let dictation = &audio_dictation::PROMPTS[props.seed as usize % audio_dictation::PROMPTS.len()];
    let is_dictation = props.mode == AuthoredExerciseMode::AudioDictation;
    let is_correct = if is_dictation {
        audio_dictation::grade(dictation, &answer.input)
    } else {
        fill_blank::grade(cloze, &answer.input)
    };
    let on_input = {
        let answer = answer.clone();
        Callback::from(move |event: InputEvent| {
            let field: web_sys::HtmlInputElement = event.target_unchecked_into();
            answer.dispatch(AuthoredAction::Edit(field.value(), event.is_composing()));
        })
    };
    let on_keydown = Callback::from(move |event: KeyboardEvent| {
        if event.key() == "Enter" && (event.is_composing() || event.key_code() == 229) {
            event.prevent_default();
        }
    });
    let on_check = {
        let answer = answer.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            answer.dispatch(AuthoredAction::Check {
                requires_playback: is_dictation,
            });
        })
    };
    let on_play = {
        let speech = environment.speech.clone();
        let answer = answer.clone();
        let transcript = dictation.transcript.to_owned();
        Callback::from(
            move |_: MouseEvent| match practice_audio::speak(&speech, &transcript) {
                Ok(()) => answer.dispatch(AuthoredAction::PlaybackSucceeded),
                Err(error) => answer.dispatch(AuthoredAction::PlaybackFailed(format!(
                    "Mandarin audio unavailable: {error:?}"
                ))),
            },
        )
    };
    let on_continue = {
        let completed = props.on_completed.clone();
        let assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(assessed) = &assessed {
                assessed.emit(ExerciseAssessment {
                    verdict: if is_correct {
                        ExerciseVerdict::Correct
                    } else {
                        ExerciseVerdict::Incorrect
                    },
                    attempts: 1,
                    mistakes: u16::from(!is_correct),
                    hints: 0,
                    assisted: false,
                    item_evidence: Vec::new(),
                });
            } else {
                completed.emit(());
            }
        })
    };
    html! {
        <div class="w-full" data-practice-authored-exercise="">
            <ExerciseSurface
                icon={if is_dictation { InstructionIcon::Listen } else { InstructionIcon::Rewrite }}
                instruction={if is_dictation { "Listen and type the Chinese sentence" } else { "Complete the missing Chinese word" }}
            >
            <p class="text-sm text-muted">
                {"Author-provided practice examples. Feedback here does not award learning mastery."}
            </p>
            {
                if is_dictation {
                    html! {
                        <div class="space-y-3">
                            <p>{"Listen and type the Mandarin sentence in Chinese characters. No transcript is shown until you check."}</p>
                            <button
                                type="button"
                                class="rounded-lg bg-brand-action px-4 py-3 font-semibold text-white"
                                onclick={on_play}
                            >
                                {"Play Mandarin audio"}
                            </button>
                            {if !answer.audio_error.is_empty() {
                                html! { <p role="alert" class="text-sm text-red-600">{answer.audio_error.clone()}</p> }
                            } else { Html::default() }}
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-3">
                            <p class="text-muted">{cloze.meaning_cue}</p>
                            <p lang="zh-CN" class="text-2xl font-semibold">
                                {cloze.sentence_before}{" ____ "}{cloze.sentence_after}
                            </p>
                        </div>
                    }
                }
            }
            <form onsubmit={on_check} class="space-y-3">
                <label class="block font-medium" for="authored-hanzi-response">
                    {if is_dictation { "Your Hanzi transcription" } else { "Missing Chinese word" }}
                </label>
                <input
                    id="authored-hanzi-response"
                    type="text"
                    lang="zh-CN"
                    autocomplete="off"
                    class="w-full rounded-lg border border-line bg-raised px-4 py-3 text-ink"
                    value={answer.input.clone()}
                    oninput={on_input}
                    onkeydown={on_keydown}
                    disabled={answer.checked}
                />
                {if !answer.checked {
                    html! {
                        <ExerciseSubmitAction label="Check answer"
                            disabled={answer.input.trim().is_empty() || answer.composing || (is_dictation && !answer.played)} />
                    }
                } else { Html::default() }}
            </form>
            {if answer.checked {
                html! {
                    <ExerciseReview verdict={if is_correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue}>
                        <p lang="zh-CN">
                            {if is_dictation { dictation.transcript.to_owned() } else {
                                format!("{}{}{}", cloze.sentence_before, cloze.accepted_hanzi[0], cloze.sentence_after)
                            }}
                        </p>
                        <p class="text-sm text-muted">
                            {if is_dictation { dictation.meaning } else { cloze.explanation }}
                        </p>
                    </ExerciseReview>
                }
            } else { Html::default() }}
            </ExerciseSurface>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictation_requires_successful_playback_and_finished_composition() {
        let state = Rc::new(AuthoredAnswer::default())
            .reduce(AuthoredAction::Edit("你好".to_owned(), true))
            .reduce(AuthoredAction::Check {
                requires_playback: true,
            });
        assert!(!state.checked);
        let state = state
            .reduce(AuthoredAction::Edit("你好".to_owned(), false))
            .reduce(AuthoredAction::Check {
                requires_playback: true,
            });
        assert!(!state.checked);
        let state = state
            .reduce(AuthoredAction::PlaybackSucceeded)
            .reduce(AuthoredAction::Check {
                requires_playback: true,
            });
        assert!(state.checked);
        assert_eq!(
            *state.reduce(AuthoredAction::Reset),
            AuthoredAnswer::default()
        );
    }

    #[test]
    fn playback_failure_does_not_enable_dictation_submit() {
        let state = Rc::new(AuthoredAnswer::default())
            .reduce(AuthoredAction::Edit("你好".to_owned(), false))
            .reduce(AuthoredAction::PlaybackFailed("unavailable".to_owned()))
            .reduce(AuthoredAction::Check {
                requires_playback: true,
            });
        assert!(!state.checked);
        assert_eq!(state.audio_error, "unavailable");
        assert!(
            state
                .reduce(AuthoredAction::Check {
                    requires_playback: false
                })
                .checked
        );
    }
}
