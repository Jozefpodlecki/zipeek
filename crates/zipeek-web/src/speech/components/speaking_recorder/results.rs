use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::speech::*;
use zipeek_ui::{attributes::DataAttributes, button::*, typography::Typography};

use super::{acoustic_view::AcousticView, checks::CheckState};
use zipeek_services::speech::AcousticComparison;

#[derive(Properties, PartialEq)]
pub(super) struct RecordingResultsProps {
    pub allowed: bool,
    pub busy: bool,
    pub suspended: bool,
    pub target: Option<PronunciationRequest>,
    pub transcription: CheckState<String>,
    pub acoustic: CheckState<AcousticComparison>,
    pub on_transcribe: Callback<MouseEvent>,
    pub on_analyze: Callback<MouseEvent>,
}

#[function_component(RecordingResults)]
pub(super) fn recording_results(props: &RecordingResultsProps) -> Html {
    let transcription = &props.transcription;
    let acoustic = &props.acoustic;
    let action_label = if props.target.is_some() {
        "Check spoken text"
    } else {
        "Transcribe locally"
    };
    html! {
        <>
            if props.allowed {
                <div class="flex flex-wrap gap-2">
                    <IconButton
                        on_click={props.on_transcribe.clone()}
                        disabled={props.busy}
                        title={action_label}
                        label={action_label}
                        variant={ButtonVariant::RaisedIcon}
                        icon={if transcription.running() { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_FILE_TEXT }}
                        width="20"
                        height="20"
                        icon_class={if transcription.running() {"animate-spin motion-reduce:animate-none"} else {""}}
                    />
                    <IconButton
                        on_click={props.on_analyze.clone()}
                        disabled={props.busy}
                        title="Compare pitch"
                        label="Compare pitch"
                        variant={ButtonVariant::RaisedIcon}
                        icon={if acoustic.running() { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_ACTIVITY }}
                        width="20"
                        height="20"
                        icon_class={if acoustic.running() {"animate-spin motion-reduce:animate-none"} else {""}}
                        data={DataAttributes::default().with("data-action", "analyze-pitch")}
                    />
                </div>
            }
            if transcription.running() {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{"Recognising speech…"}</p>
            }
            if let CheckState::Finished(result) = transcription {
                <p
                    role={if result.is_ok() {"status"} else {"alert"}}
                    class="text-sm"
                >
                    {if result.is_ok() {"Mandarin transcript: "} else {"Transcription failed: "}}
                    if let Ok(text) = result {
                        <span lang="zh-CN">{text}</span>
                    } else if let Err(error) = result {
                        {error}
                    }
                </p>
                if let (Some(target), Ok(transcript)) = (&props.target, result) {
                    <TargetVerificationView
                        target={target.clone()}
                        transcript={transcript.clone()}
                    />
                }
            }
            if acoustic.running() {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{"Measuring pitch…"}</p>
            }
            if let CheckState::Finished(result) = acoustic {
                {match result {
                    Ok(comparison) => html! {
                        <AcousticView
                            comparison={comparison.clone()}
                            suspended={props.suspended}
                        />
                    },
                    Err(error) => html! {
                        <p
                            role="alert"
                            class="text-sm text-danger"
                        >
                            {error}
                        </p>
                    },
                }}
            }
        </>
    }
}

#[derive(Properties, PartialEq)]
struct TargetVerificationProps {
    target: PronunciationRequest,
    transcript: String,
}

#[function_component(TargetVerificationView)]
fn target_verification_view(props: &TargetVerificationProps) -> Html {
    let verdict = props.target.verify_transcript(&props.transcript);
    let message = match verdict {
        TargetVerification::Match => "Recognised text matches the target.",
        TargetVerification::DifferentTranscript => {
            "Recognised text differs from the target. Listen and try again."
        }
        TargetVerification::NoRecognizedText => {
            "No spoken text was recognised. Try recording again."
        }
        TargetVerification::UnsupportedTarget => {
            "Text verification is unavailable for this target."
        }
    };
    html! {
        <div
            class="space-y-1"
            role="status"
            data-component="target-verification"
        >
            <p class={Typography::BodyMuted.class()}>{message}</p>
            <p class="text-sm">{"Expected: "}<span lang="zh-CN">{props.target.text()}</span></p>
            <p class={Typography::Caption.class()}>{"Text recognition only; pronunciation and tones are not assessed."}</p>
        </div>
    }
}
