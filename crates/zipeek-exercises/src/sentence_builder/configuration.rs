use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceBuilderOptions {
    pub automatic_check: bool,
    pub retry_incorrect: bool,
    #[serde(default)]
    pub show_slots: bool,
    #[serde(default)]
    pub play_tile_audio: bool,
    #[serde(default)]
    pub play_sentence_audio: bool,
}

impl Default for SentenceBuilderOptions {
    fn default() -> Self {
        Self {
            automatic_check: false,
            retry_incorrect: true,
            show_slots: false,
            play_tile_audio: false,
            play_sentence_audio: false,
        }
    }
}
