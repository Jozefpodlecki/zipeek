use std::rc::Rc;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::{audio_dictation, fill_blank};

use super::feedback::{ExerciseReview, ExerciseSubmitAction, FeedbackVerdict};
use super::instruction::InstructionIcon;
use super::surface::ExerciseSurface;
use crate::{
    components::input::{ChineseInputMode, ChineseTextInput},
    hooks::use_app_environment,
    services::practice_session_store::{ExerciseAssessment, ExerciseVerdict},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthoredExerciseMode {
    FillBlank,
    AudioDictation,
}

#[derive(Properties, PartialEq)]
pub struct AuthoredExerciseProps {
    pub mode: AuthoredExerciseMode,
    pub(crate) options: crate::models::AuthoredOptions,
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
    plays: u8,
    audio_error: String,
}

enum AuthoredAction {
    Reset,
    Edit(String),
    Composition(bool),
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
            AuthoredAction::Edit(value) if !next.checked => next.input = value,
            AuthoredAction::Composition(composing) => next.composing = composing,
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
                next.plays = next.plays.saturating_add(1);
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
    let typography = environment.preferences.read().exercise_typography();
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
    let use_tiles = !is_dictation && (props.options.cloze_mode == 1 || (props.options.cloze_mode == 2 && props.seed % 2 == 0));
    let is_correct = if is_dictation {
        if props.options.dictation_strict { audio_dictation::grade(dictation, &answer.input) && answer.input.trim().ends_with('。') } else { audio_dictation::grade(dictation, &answer.input) }
    } else {
        fill_blank::grade(cloze, &answer.input)
    };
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
    let playback_allowed = props.options.dictation_replays == 0 || answer.plays < props.options.dictation_replays;
    let on_play = {
        let speech = environment.speech.clone();
        let answer = answer.clone();
        let transcript = dictation.transcript.to_owned();
        Callback::from(
            move |_: MouseEvent| { if !playback_allowed || answer.checked { return; } match speech.speak_mandarin(&transcript) {
                Ok(()) => answer.dispatch(AuthoredAction::PlaybackSucceeded),
                Err(error) => answer.dispatch(AuthoredAction::PlaybackFailed(format!(
                    "Mandarin audio unavailable: {error:?}"
                ))),
            } },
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
                icon={InstructionIcon::Exercise(if is_dictation { "audio-dictation" } else { "fill-blank" })}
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
                                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent" title="Play Mandarin audio" aria-label="Play Mandarin audio"
                                onclick={on_play} disabled={!playback_allowed || answer.checked}
                            >
                                <Icon data={IconData::LUCIDE_VOLUME_2} width="20" height="20" />
                            </button>
                            {if !answer.audio_error.is_empty() {
                                html! { <p role="alert" class="text-sm text-red-600">{answer.audio_error.clone()}</p> }
                            } else { Html::default() }}
                        </div>
                    }
                } else {
                    html! {
                        <div class="space-y-3">
                            if props.options.cloze_meaning { <p class="text-muted">{cloze.meaning_cue}</p> }
                            <p lang="zh-CN" class={classes!("font-semibold", typography.prompt())}>
                                {cloze.sentence_before}{" ____ "}{cloze.sentence_after}
                            </p>
                        </div>
                    }
                }
            }
            <form onsubmit={on_check} class="space-y-3">
                if use_tiles {
                    <div class="flex flex-wrap gap-2" role="group" aria-label="Missing word choices">
                    {for fill_blank::choices(cloze, props.seed).into_iter().map(|word| {
                        let choose = on_input.reform(move |_: MouseEvent| word.to_owned());
                        html! { <button key={word} type="button" onclick={choose} disabled={answer.checked} aria-pressed={(answer.input == word).to_string()} class={classes!("rounded-lg", "border", "border-line", "bg-raised", "px-4", "py-2", "aria-pressed:border-accent", "aria-pressed:bg-accent-soft", "disabled:opacity-60", typography.tile())} lang="zh-Hans">{word}</button> }
                    })}
                    </div>
                } else {
                <label class="block font-medium" for="authored-hanzi-response">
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
                        <p lang="zh-CN" class={typography.tile()}>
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
            .reduce(AuthoredAction::Edit("你好".to_owned())).reduce(AuthoredAction::Composition(true))
            .reduce(AuthoredAction::Check {
                requires_playback: true,
            });
        assert!(!state.checked);
        let state = state
            .reduce(AuthoredAction::Edit("你好".to_owned())).reduce(AuthoredAction::Composition(false))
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
            .reduce(AuthoredAction::Edit("你好".to_owned())).reduce(AuthoredAction::Composition(false))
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
