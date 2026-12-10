use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerPolicy {
    #[default]
    Advance,
    RetryUntilCorrect,
}

impl AnswerPolicy {
    pub const fn from_retry(retry: bool) -> Self {
        if retry {
            Self::RetryUntilCorrect
        } else {
            Self::Advance
        }
    }
}
