mod completion;
mod generation;
mod models;
mod native_ai;
mod realtime;
mod runtime;
mod scene;
mod sentence_assessment;
mod translation;

pub use generation::{MAX_SENTENCE_TARGETS, SentenceComplexity, SentenceTarget};
pub use models::TranslationTask;
pub use models::{AiConfiguration, AiConnectionTrace, AiTraceMessage, TranslationOutcome};
pub use runtime::AiRuntime;
mod hooks;

pub use hooks::use_ai_runtime;
