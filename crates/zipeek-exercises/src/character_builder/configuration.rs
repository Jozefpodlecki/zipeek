use serde::{Deserialize, Serialize};
use crate::answer_policy::AnswerPolicy;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioPreference {
    #[default]
    Hidden,
    Manual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterBuilderOptions {
    pub answer_policy: AnswerPolicy,
    pub audio: AudioPreference,
    #[serde(default)]
    pub automatic_check: bool,
}
