use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceBuilderOptions {
    pub automatic_check: bool,
    pub retry_incorrect: bool,
    #[serde(default)]
    pub show_slots: bool,
}

impl Default for SentenceBuilderOptions {
    fn default() -> Self {
        Self {
            automatic_check: false,
            retry_incorrect: true,
            show_slots: false,
        }
    }
}

