use serde::Serialize;

pub const MAX_SENTENCE_TARGETS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SentenceComplexity {
    Simple,
    #[default]
    Natural,
    Advanced,
}

impl SentenceComplexity {
    pub fn key(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Natural => "natural",
            Self::Advanced => "advanced",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Serialize)]
pub struct SentenceTarget {
    pub hanzi: String,
    pub pinyin: String,
    pub meaning: String,
}

impl SentenceTarget {
    pub fn valid(&self) -> bool {
        !self.hanzi.trim().is_empty()
            && self.hanzi.chars().count() <= 32
            && self.pinyin.chars().count() <= 128
            && self.meaning.chars().count() <= 1000
    }
}
