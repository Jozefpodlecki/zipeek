use crate::answer_policy::AnswerPolicy;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioPreference {
    #[default]
    Hidden,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterBuilderOptions {
    pub answer_policy: AnswerPolicy,
    pub audio: AudioPreference,
    #[serde(default = "automatic_check_default")]
    pub automatic_check: bool,
}

fn automatic_check_default() -> bool {
    true
}

impl Default for CharacterBuilderOptions {
    fn default() -> Self {
        Self {
            answer_policy: Default::default(),
            audio: Default::default(),
            automatic_check: automatic_check_default(),
        }
    }
}
