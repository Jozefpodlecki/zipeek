use crate::AiClientError;

#[derive(Debug, PartialEq, Eq)]
pub enum TextCompletionOutcome {
    Completed(String),
    EmptyStop { reasoning_chars: usize },
}

impl TextCompletionOutcome {
    pub fn into_text(self) -> Result<String, AiClientError> {
        match self {
            Self::Completed(text) => Ok(text),
            Self::EmptyStop { reasoning_chars } => Err(AiClientError::Message(format!(
                "AI returned no text response (finish_reason=stop, reasoning_chars={reasoning_chars})"
            ))),
        }
    }
}
