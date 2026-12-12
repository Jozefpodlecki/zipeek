use zipeek_ai_core::GenerationError;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

pub fn generation_failure(error: &GenerationError) -> AiFailure {
    let class = match error {
        GenerationError::InvalidRequest(_) | GenerationError::UnsupportedCapability(_) => {
            AiFailureClass::RequestRejected
        }
        GenerationError::ModelUnavailable(_) => AiFailureClass::Unavailable,
        GenerationError::Cancelled => AiFailureClass::Cancelled,
        GenerationError::Backend(_) => AiFailureClass::Transient,
        GenerationError::InvalidResponse(_) => AiFailureClass::InvalidResponse,
        GenerationError::OutputLimit(_) => AiFailureClass::OutputLimit,
    };
    AiFailure::new(class, error.to_string())
}
