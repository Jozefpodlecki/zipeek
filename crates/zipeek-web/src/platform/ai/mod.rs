pub use zipeek_services::ai::{AiRuntime, AiConfiguration, AiConnectionTrace, TranslationOutcome, TranslationTask};
mod hooks;
pub use hooks::use_ai_runtime;

use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

fn log_ai_failure(error: &AiFailure) {
    log::warn!(
        "Language AI failure class={:?} status={:?}: {}",
        error.class,
        error.status,
        error.detail
    );
}

pub fn ai_failure_message(error: AiFailure) -> String {
    log_ai_failure(&error);
    match error.class {
        AiFailureClass::Cancelled => "AI request cancelled.",
        AiFailureClass::Deadline => "The AI response timed out. Try again.",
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
