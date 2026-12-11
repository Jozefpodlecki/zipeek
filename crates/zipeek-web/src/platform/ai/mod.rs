mod completion;
use zipeek_ai_protocol::failure::AiFailure;
mod models;
mod native_ai;
mod realtime;
mod runtime;
mod scene;
mod sentence_assessment;
mod translation;

pub use models::TranslationTask;
pub use models::{AiConfiguration, AiConnectionTrace, AiTraceMessage, TranslationOutcome};
pub use runtime::AiRuntime;
mod hooks;

pub use hooks::use_ai_runtime;

pub fn ai_failure_message(error: AiFailure) -> String {
    log::warn!(
        "Language AI failure class={:?} status={:?}: {}",
        error.class,
        error.status,
        error.detail
    );
    error.user_message().to_owned()
}
