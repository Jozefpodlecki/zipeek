#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

mod capabilities;
mod client;
pub use capabilities::{CapabilitySupport, ProviderCapabilities};
mod config;
mod context;

pub use context::{ContextBudget, ContextUsage, estimate_tokens};
mod diagnostics;
mod error;
mod message;
mod prompts;
mod protocol;
mod stream;
mod structured;
mod text_outcome;

pub use text_outcome::TextCompletionOutcome;
mod tools;

pub use client::{AiClient, CompletionOptions, discover_models};
pub use error::{AiClientError, AiFailure, AiFailureClass};
pub use message::{ChatMessage, ChatRole};
pub use prompts::{
    TranslationDirection, connectivity_messages, translation_messages, validate_source,
};
pub use stream::StreamUpdate;
pub use structured::ResponseFormat;
pub use tools::{ToolTurnOutcome, ToolTurnRequest};
pub use zipeek_ai_protocol::realtime::RealtimeReasoningMode;
pub use zipeek_ai_protocol::tool_calling::{
    CalledFunction, FunctionDefinition, FunctionName, ToolCall, ToolChoice, ToolDefinition,
    ToolFinishReason, ToolMessage, ToolMode, ToolRole, ToolTurn, ToolType,
};
