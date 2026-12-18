use yew::prelude::*;
use zipeek_ai_protocol::failure::*;
use zipeek_services::ai::AiRuntime;

pub fn ai_failure_message(error: AiFailure) -> String {
    log::warn!(
        "Language AI failure class={:?} status={:?}: {}",
        error.class,
        error.status,
        error.detail
    );
    match error.class {
        AiFailureClass::Cancelled => "AI request cancelled.",
        AiFailureClass::Deadline => "The AI response timed out. Try again.",
        AiFailureClass::TransportTimeout => "The AI connection timed out. Try again.",
        AiFailureClass::Busy => "The AI service is busy. Try again shortly.",
        AiFailureClass::Transient => "AI generation failed. Try again shortly.",
        AiFailureClass::Unavailable => {
            "The AI service is unavailable. Check the service in Settings and try again."
        }
        AiFailureClass::AuthenticationRequired => {
            "AI access was denied. Check your credentials in Settings."
        }
        AiFailureClass::RequestRejected => {
            "The AI provider rejected this request. Check the selected model and its capabilities in Settings."
        }
        AiFailureClass::OutputLimit => {
            "The AI response reached its output limit. Try a smaller request."
        }
        AiFailureClass::ContextBudget => {
            "This request exceeds the AI model's context capacity. Try a smaller request."
        }
        AiFailureClass::EmptyCompletion => "The AI returned no usable content. Try again.",
        AiFailureClass::InvalidResponse => "The model returned an invalid response. Try again or choose another model.",
        AiFailureClass::Permanent => {
            "The AI request could not be completed. Check the AI configuration in Settings."
        }
    }
    .to_owned()
}

#[hook]
pub fn use_ai_runtime() -> AiRuntime {
    use_context::<AiRuntime>().expect("Application ai provider is required")
}
