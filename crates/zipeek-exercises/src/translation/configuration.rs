use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceTranslationConfiguration {
    pub direction: String,
    pub show_pinyin: bool,
    #[serde(default)]
    pub show_slots: bool,
    #[serde(default)]
    pub highlight_boundary_words: bool,
    #[serde(default)]
    pub play_source_audio: bool,
}

impl Default for SentenceTranslationConfiguration {
    fn default() -> Self {
        Self {
            direction: default_translation_direction(),
            show_pinyin: true,
            show_slots: false,
            highlight_boundary_words: false,
            play_source_audio: false,
        }
    }
}

fn default_translation_direction() -> String {
    "mixed".to_owned()
}

pub fn valid_translation_direction(direction: &str) -> bool {
    matches!(direction, "mixed" | "zh-to-en" | "en-to-zh")
}

