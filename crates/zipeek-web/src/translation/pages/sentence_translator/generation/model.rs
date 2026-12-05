use crate::platform::ai::MAX_SENTENCE_TARGETS;
pub use crate::platform::ai::SentenceTarget as TargetWord;
use zipeek_core::Word;

impl From<Word> for TargetWord {
    fn from(word: Word) -> Self {
        Self {
            hanzi: word.simplified,
            pinyin: word.pinyin,
            meaning: word.english.unwrap_or_default(),
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct TargetVocabulary(Vec<TargetWord>);

impl TargetVocabulary {
    pub fn from_initial(target: TargetWord) -> Self {
        if target.valid() {
            Self(vec![target])
        } else {
            Self::default()
        }
    }

    pub fn words(&self) -> &[TargetWord] {
        &self.0
    }

    pub fn contains(&self, target: &TargetWord) -> bool {
        self.0.contains(target)
    }

    pub fn can_select(&self, target: &TargetWord) -> bool {
        target.valid()
            && (self.0.len() < MAX_SENTENCE_TARGETS
                || self.0.iter().any(|word| word.hanzi == target.hanzi))
    }

    pub fn toggle(&mut self, target: TargetWord) {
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

pub fn display_meaning(meaning: &str) -> String {
    meaning.replace('|', " · ")
}
