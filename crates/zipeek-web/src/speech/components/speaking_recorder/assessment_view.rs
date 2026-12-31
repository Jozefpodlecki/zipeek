use yew::prelude::*;
use zipeek_application::speech::{PronunciationFeedback, ReferenceDifference, TargetVerification};
use zipeek_browser::local_speech::{AssessmentResult, UnavailableReason};
use zipeek_services::speech::PronunciationAssessment;

use super::checks::CheckState;

#[derive(Properties, PartialEq)]
pub(super) struct AssessmentViewProps {
    pub state: CheckState<PronunciationAssessment>,
}

#[function_component(AssessmentView)]
pub(super) fn assessment_view(props: &AssessmentViewProps) -> Html {
    match &props.state {
        CheckState::Finished(Err(error)) => html! {
            <p role="alert" class="text-muted">{"Assessment unavailable: "}{error}</p>
        },
        CheckState::Finished(Ok(report)) => {
            let transcript = match report.verification {
                TargetVerification::Match => {
                    "Recognized words match. This does not verify pronunciation."
                }
                TargetVerification::NoRecognizedText => {
                    "No speech recognized. Try recording again."
                }
                _ => "Recognized words differ from the target. Try recording again.",
            };
            html! {
                <div data-component="pronunciation-assessment" class="space-y-3">
                    <p class="text-muted">{transcript}</p>
                    if !report.transcript.is_empty() {
                        <p>{"Heard: "}<span lang="zh-Hans">{&report.transcript}</span></p>
                    }
                    if let Some(reason) = &report.unavailable {
                        <p class="text-muted">{reason}</p>
                    }
                    if let Some(comparison) = &report.comparison {
                        {match comparison {
                            AssessmentResult::Unavailable(reason) => html! {
                                <p class="text-muted">{unavailable(*reason)}</p>
                            },
                            AssessmentResult::Compared(syllables) => html! {
                                <>
                                    <ul class="space-y-2 text-left">
                                        {for syllables.iter().enumerate().map(|(index, syllable)| {
                                            let feedback = PronunciationFeedback::provisional(
                                                syllable.spectral_distance,
                                                syllable.pitch_difference_semitones,
                                                syllable.voiced_fraction,
                                            );
                                            html! {
                                                <li key={index} class="rounded-lg border border-line bg-surface p-3" data-syllable={index.to_string()}>
                                                    <span class="font-semibold">{&syllable.reading}</span>
                                                    <span class="ml-2 text-xs text-muted">{format!("{:.2}–{:.2} s", syllable.start_ms as f32 / 1000.0, syllable.end_ms as f32 / 1000.0)}</span>
                                                    <p>{sound(feedback.sound)}</p>
                                                    <p>{pitch(feedback.pitch)}</p>
                                                </li>
                                            }
                                        })}
                                    </ul>
                                    <p class="text-xs text-muted">{"Compared with isolated recorded syllables. Natural speech, tone sandhi and different voices can change the result. These differences are practice hints, not correctness judgments."}</p>
                                </>
                            },
                        }}
                    }
                </div>
            }
        }
        _ => Html::default(),
    }
}

fn sound(value: ReferenceDifference) -> &'static str {
    match value {
        ReferenceDifference::Small => "Sound pattern: small difference from reference",
        ReferenceDifference::Noticeable => "Sound pattern differs; listen and try again",
        ReferenceDifference::Unavailable => "Sound pattern could not be compared",
    }
}

fn pitch(value: ReferenceDifference) -> &'static str {
    match value {
        ReferenceDifference::Small => "Pitch shape: small difference from reference",
        ReferenceDifference::Noticeable => "Pitch shape differs; listen to the reference tone",
        ReferenceDifference::Unavailable => "Not enough clear voiced audio to compare pitch",
    }
}

fn unavailable(reason: UnavailableReason) -> &'static str {
    match reason {
        UnavailableReason::TooQuiet => {
            "Recording is too quiet. Move closer to the microphone and try again."
        }
        UnavailableReason::Clipped => {
            "Recording is distorted. Lower microphone input or move farther away."
        }
        UnavailableReason::TooShort => "Recording is too short. Record the complete word again.",
        UnavailableReason::Alignment => {
            "Syllables could not be aligned reliably. Listen to the reference and record again at a steady pace."
        }
        UnavailableReason::Reference => {
            "The recorded reference could not be analysed. Continue without assessment or choose another word."
        }
    }
}
