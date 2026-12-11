use serde::Serialize;
use zipeek_core::Word;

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

impl From<Word> for SentenceTarget {
    fn from(word: Word) -> Self {
        Self {
            hanzi: word.simplified,
            pinyin: word.pinyin,
            meaning: word.english.unwrap_or_default(),
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct TargetVocabulary(Vec<SentenceTarget>);

impl TargetVocabulary {
    pub fn from_initial(target: SentenceTarget) -> Self {
        if target.valid() {
            Self(vec![target])
        } else {
            Self::default()
        }
    }

    pub fn words(&self) -> &[SentenceTarget] {
        &self.0
    }

    pub fn contains(&self, target: &SentenceTarget) -> bool {
        self.0.contains(target)
    }

    pub fn can_select(&self, target: &SentenceTarget) -> bool {
        target.valid()
            && (self.0.len() < MAX_SENTENCE_TARGETS
                || self.0.iter().any(|word| word.hanzi == target.hanzi))
    }

    pub fn toggle(&mut self, target: SentenceTarget) {
        if !self.can_select(&target) {
            return;
        }
        if let Some(index) = self.0.iter().position(|word| word.hanzi == target.hanzi) {
            if self.0[index] == target {
                self.0.remove(index);
            } else {
                self.0[index] = target;
            }
        } else {
            self.0.push(target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_SENTENCE_TARGETS, SentenceTarget, TargetVocabulary};

    fn target(hanzi: &str, meaning: &str) -> SentenceTarget {
        SentenceTarget {
            hanzi: hanzi.into(),
            pinyin: "hao3".into(),
            meaning: meaning.into(),
        }
    }

    #[test]
    fn replacement_of_same_word_preserves_selection_count_and_order() {
        let mut selection = TargetVocabulary::from_initial(target("\u{597d}", "good"));
        selection.toggle(target("\u{4f60}", "you"));
        selection.toggle(target("\u{597d}", "fine"));
        assert_eq!(selection.words().len(), 2);
        assert_eq!(selection.words()[0].meaning, "fine");
        selection.toggle(target("\u{597d}", "fine"));
        assert_eq!(selection.words().len(), 1);
        assert_eq!(selection.words()[0].hanzi, "\u{4f60}");
    }

    #[test]
    fn full_selection_accepts_replacement_but_rejects_additions() {
        let mut selection = TargetVocabulary::default();
        for index in 0..MAX_SENTENCE_TARGETS {
            selection.toggle(target(&index.to_string(), "word"));
        }
        assert!(!selection.can_select(&target("new", "word")));
        selection.toggle(target("new", "word"));
        selection.toggle(target("0", "replacement"));
        assert_eq!(selection.words().len(), MAX_SENTENCE_TARGETS);
        assert_eq!(selection.words()[0].meaning, "replacement");
    }

    #[test]
    fn invalid_targets_cannot_enter_or_replace_the_selection() {
        let mut selection = TargetVocabulary::from_initial(target("", "empty"));
        selection.toggle(target(&"\u{5b57}".repeat(33), "too long"));
        assert!(selection.words().is_empty());
        selection.toggle(target("\u{5b57}", "valid"));
        selection.toggle(target("\u{5b57}", &"x".repeat(1001)));
        assert_eq!(selection.words()[0].meaning, "valid");
    }
}
