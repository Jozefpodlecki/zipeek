use serde::Serialize;

use crate::AiClientError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextBudget {
    pub window_tokens: u32,
    pub reserve_tokens: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextUsage {
    pub estimated_input_tokens: usize,
    pub input_limit: usize,
    pub serialized_bytes: usize,
}

impl ContextBudget {
    pub fn measure<T: Serialize>(
        self,
        input: &T,
        output_tokens: u32,
    ) -> Result<ContextUsage, AiClientError> {
        let input_limit = self
            .window_tokens
            .checked_sub(self.reserve_tokens)
            .and_then(|remaining| remaining.checked_sub(output_tokens))
            .filter(|remaining| *remaining > 0)
            .ok_or(AiClientError::ContextBudget)? as usize;
        let serialized = serde_json::to_vec(input).map_err(AiClientError::Json)?;
        Ok(ContextUsage {
            estimated_input_tokens: estimate_tokens(&serialized),
            input_limit,
            serialized_bytes: serialized.len(),
        })
    }
}

impl ContextUsage {
    pub fn fits(self) -> bool {
        self.estimated_input_tokens <= self.input_limit
    }
}

pub fn estimate_tokens(bytes: &[u8]) -> usize {
    let mut tokens = 0usize;
    let mut ascii_run = 0usize;
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() {
            ascii_run += 1;
        } else {
            tokens += ascii_run.div_ceil(3);
            ascii_run = 0;
            tokens += 1;
        }
    }
    tokens + ascii_run.div_ceil(3)
}

#[cfg(test)]
mod tests {
    use super::{ContextBudget, estimate_tokens};

    #[test]
    fn budgets_reserve_output_and_template_overhead() {
        let budget = ContextBudget {
            window_tokens: 20_000,
            reserve_tokens: 1024,
        };
        let usage = budget.measure(&"你好", 2048).unwrap();
        assert_eq!(usage.input_limit, 16_928);
        assert_eq!(usage.estimated_input_tokens, 8);
        assert!(usage.fits());
        assert!(budget.measure(&"", 19_000).is_err());
    }

    #[test]
    fn chinese_and_json_punctuation_are_not_counted_as_english_words() {
        assert_eq!(estimate_tokens("香蕉".as_bytes()), 6);
        assert_eq!(estimate_tokens(b"abc123"), 2);
        assert_eq!(estimate_tokens(b"{}[],:"), 6);
    }
}
