#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]
use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;

mod tools;
pub use tools::*;

use std::{
    error::Error,
    fmt,
    future::Future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReasoningMode {
    #[default]
    Auto,
    Disabled,
    Enabled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GenerationOptions {
    pub max_output_tokens: u32,
    pub temperature: f32,
    pub reasoning: ReasoningMode,
}

impl Default for GenerationOptions {
    fn default() -> Self {
        Self {
            max_output_tokens: 512,
            temperature: 0.2,
            reasoning: ReasoningMode::Auto,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GenerationFormat {
    #[default]
    Text,
    ImageScene,
    SentencePair,
    SentenceTransformation,
    TranslationEvaluation,
    StoryBuilder,
    StorySentences,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    JsonSchema {
        name: String,
        schema_json: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GenerationRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub options: GenerationOptions,
    pub format: GenerationFormat,
    pub tools: Vec<ToolDefinition>,
    pub tool_choice: ToolChoice,
}

impl GenerationRequest {
    pub fn validate(&self) -> Result<(), GenerationError> {
        if self.model.trim().is_empty() {
            return Err(GenerationError::InvalidRequest("model identifier is empty"));
        }
        tools::validate(self)?;
        if self.options.max_output_tokens == 0 {
            return Err(GenerationError::InvalidRequest(
                "max_output_tokens must be positive",
            ));
        }
        if !self.options.temperature.is_finite() || !(0.0..=2.0).contains(&self.options.temperature)
        {
            return Err(GenerationError::InvalidRequest(
                "temperature must be between 0 and 2",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerationEvent {
    Content(String),
    Reasoning(String),
    ToolCalls(Vec<ToolCall>),
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationError {
    InvalidRequest(&'static str),
    ModelUnavailable(String),
    Cancelled,
    Backend(String),
    InvalidResponse(String),
    OutputLimit(String),
    UnsupportedCapability(String),
}

impl Display for GenerationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::InvalidRequest(reason) => write!(f, "invalid generation request: {reason}"),
            Self::ModelUnavailable(model) => write!(f, "model unavailable: {model}"),
            Self::Cancelled => f.write_str("generation cancelled"),
            Self::UnsupportedCapability(reason) => write!(f, "unsupported capability: {reason}"),
            Self::Backend(reason) => write!(f, "generation backend failed: {reason}"),
            Self::InvalidResponse(reason) => write!(f, "invalid model response: {reason}"),
            Self::OutputLimit(reason) => write!(f, "model output limit: {reason}"),
        }
    }
}

impl Error for GenerationError {}

#[derive(Clone, Debug, Default)]
pub struct GenerationCancellation(Arc<AtomicBool>);

impl GenerationCancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub type GenerationFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), GenerationError>> + Send + 'a>>;

pub trait GenerationBackend: Send + Sync {
    fn tool_support(&self) -> ToolSupport {
        ToolSupport::Unsupported
    }

    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a>;
}

#[cfg(test)]
mod tests {
    use std::task::{Context, Poll, Waker};

    use super::*;

    fn request() -> GenerationRequest {
        GenerationRequest {
            model: "local-model".to_owned(),
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "你好".to_owned(),
                tool_calls: vec![],
                tool_call_id: None,
            }],
            options: GenerationOptions::default(),
            format: GenerationFormat::Text,
            tools: vec![],
            tool_choice: ToolChoice::Auto,
        }
    }

    #[test]
    fn validates_model_messages_and_generation_bounds() {
        assert!(request().validate().is_ok());
        let mut invalid = request();
        invalid.model = " ".into();
        assert!(invalid.validate().is_err());
        invalid = request();
        invalid.messages.clear();
        assert!(invalid.validate().is_err());
        invalid = request();
        invalid.messages[0].content.clear();
        assert!(invalid.validate().is_err());
        invalid = request();
        invalid.options.temperature = f32::NAN;
        assert!(invalid.validate().is_err());
        invalid.options.temperature = 2.1;
        assert!(invalid.validate().is_err());
        invalid = request();
        invalid.options.max_output_tokens = 0;
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn tool_history_requires_correlated_results_and_allows_empty_assistant_text() {
        let mut request = request();
        request.messages.push(ChatMessage {
            role: ChatRole::Assistant,
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "one".into(),
                name: "lookup".into(),
                arguments: "{}".into(),
            }],
            tool_call_id: None,
        });
        assert!(request.validate().is_err());
        request.messages.push(ChatMessage {
            role: ChatRole::Tool,
            content: "{}".into(),
            tool_calls: vec![],
            tool_call_id: Some("one".into()),
        });
        assert!(request.validate().is_ok());
        request.messages.last_mut().unwrap().tool_call_id = Some("other".into());
        assert!(request.validate().is_err());
    }

    #[test]
    fn cancellation_is_shared_between_clones() {
        let original = GenerationCancellation::default();
        let worker = original.clone();
        assert!(!worker.is_cancelled());
        original.cancel();
        assert!(worker.is_cancelled());
    }

    struct FakeBackend;

    impl GenerationBackend for FakeBackend {
        fn generate<'a>(
            &'a self,
            request: GenerationRequest,
            cancellation: GenerationCancellation,
            on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
        ) -> GenerationFuture<'a> {
            Box::pin(async move {
                request.validate()?;
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                on_event(GenerationEvent::Content("你好".to_owned()));
                on_event(GenerationEvent::Complete);
                Ok(())
            })
        }
    }

    #[test]
    fn cancelled_generation_emits_no_content() {
        let cancellation = GenerationCancellation::default();
        cancellation.cancel();
        let mut events = Vec::new();
        {
            let mut callback = |event| events.push(event);
            let mut future = FakeBackend.generate(request(), cancellation, &mut callback);

            let mut cx = Context::from_waker(Waker::noop());
            assert_eq!(
                future.as_mut().poll(&mut cx),
                Poll::Ready(Err(GenerationError::Cancelled))
            );
        }
        assert!(events.is_empty());
    }

    #[test]
    fn backend_contract_reports_deltas_and_completion() {
        let mut events = Vec::new();
        {
            let mut callback = |event| events.push(event);
            let mut future =
                FakeBackend.generate(request(), GenerationCancellation::default(), &mut callback);

            let mut cx = Context::from_waker(Waker::noop());
            assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(Ok(())));
        }
        assert_eq!(
            events,
            vec![
                GenerationEvent::Content("你好".into()),
                GenerationEvent::Complete
            ]
        );
    }
}
