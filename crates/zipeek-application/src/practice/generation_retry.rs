use super::{GenerationAttemptSummary, GenerationError, GenerationFailure, GenerationStage};
use std::future::Future;

pub const DEFAULT_GENERATION_RETRIES: u8 = 2;
pub const MAX_GENERATION_RETRIES: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationRetryPolicy(u8);

impl GenerationRetryPolicy {
    pub fn new(retries: u8) -> Self {
        Self(retries.min(MAX_GENERATION_RETRIES))
    }

    pub fn max_attempts(self) -> u8 {
        self.0 + 1
    }

    fn should_retry(self, failure: &GenerationFailure, previous: usize) -> bool {
        previous < usize::from(self.0)
            && (failure.stage == GenerationStage::ModelResponseValidation
                || (failure.stage == GenerationStage::ContentValidation
                    && failure.response.is_some()))
    }

    pub async fn run<T, F, Fut>(self, mut generate: F) -> Result<T, GenerationError>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, GenerationError>>,
    {
        let mut previous = Vec::new();
        loop {
            match generate().await {
                Ok(value) => return Ok(value),
                Err(error) => {
                    let mut failure = error.into_failure();
                    if self.should_retry(&failure, previous.len()) {
                        previous.push(GenerationAttemptSummary {
                            message: failure.message,
                            stage: failure.stage,
                        });
                        continue;
                    }
                    failure.previous_attempts = previous;
                    return Err(GenerationError::Diagnosed(Box::new(failure)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_only_received_invalid_content_within_budget() {
        let policy = GenerationRetryPolicy::new(2);
        let mut failure = GenerationFailure::from("invalid".to_owned());
        assert!(!policy.should_retry(&failure, 0));
        failure.stage = GenerationStage::ContentValidation;
        assert!(!policy.should_retry(&failure, 0));
        failure.response = Some("{}".to_owned());
        assert!(policy.should_retry(&failure, 0));
        assert!(policy.should_retry(&failure, 1));
        assert!(!policy.should_retry(&failure, 2));
        assert!(!GenerationRetryPolicy::new(0).should_retry(&failure, 0));
        failure.stage = GenerationStage::ModelResponseValidation;
        failure.response = None;
        assert!(policy.should_retry(&failure, 0));
        assert!(!policy.should_retry(&failure, 2));
        failure.stage = GenerationStage::Request;
        assert!(!policy.should_retry(&failure, 0));
        assert_eq!(GenerationRetryPolicy::new(u8::MAX).max_attempts(), 6);
    }
}
