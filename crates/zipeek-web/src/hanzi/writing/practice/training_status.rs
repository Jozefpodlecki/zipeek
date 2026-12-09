use zipeek_ui::typography::Typography;
use super::controller::AttemptFeedback;
use super::stroke_loading::StrokeStudy;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct HanziTrainingStatusProps {
    pub study: Option<Result<StrokeStudy, String>>,
    pub feedback: Option<AttemptFeedback>,
}

#[function_component(HanziTrainingStatus)]
pub fn hanzi_training_status(props: &HanziTrainingStatusProps) -> Html {
    let status = match &props.study {
        Some(Err(_)) => "error",
        _ if matches!(
            props.feedback,
            Some(
                AttemptFeedback::Rejected(_)
                    | AttemptFeedback::Assisting
                    | AttemptFeedback::Assisted
            )
        ) =>
        {
            "rejected"
        }
        _ => props.feedback.map(AttemptFeedback::kind).unwrap_or("idle"),
    };
    html! {
        <div
            class={if matches!(&props.study, Some(Err(_))) { "text-sm" } else { "sr-only" }}
            data-component="hanzi-training-status"
            data-state={status}
            data-hanzi-training-status-slot=""
        >
            if let Some(Err(error)) = &props.study {
                <p
                    role="alert"
                    data-hanzi-training-status="error"
                    class={Typography::BodyMuted.class()}
                >
                    {error}
                </p>
            } else if matches!(props.feedback, Some(AttemptFeedback::Rejected(_) | AttemptFeedback::Assisting | AttemptFeedback::Assisted)) {
                <p
                    role="status"
                    aria-live="polite"
                    data-hanzi-training-status="rejected"
                    class="sr-only"
                >
                    {props.feedback.map(AttemptFeedback::label).unwrap_or_default()}
                </p>
            } else if let Some(feedback) = props.feedback {
                <p
                    role="status"
                    aria-live="polite"
                    data-hanzi-training-status={feedback.kind()}
                    class="sr-only"
                >
                    {feedback.label()}
                </p>
            }
        </div>
    }
}
