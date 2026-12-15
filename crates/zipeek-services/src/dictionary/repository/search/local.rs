use zipeek_core::{PinyinMatch, PinyinSearch, Word};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MatchRank {
    WrittenExact,
    Pronunciation(PinyinMatch),
    WrittenPrefix,
    WrittenSubsequence,
    MeaningExact,
    MeaningPrefix,
    MeaningSubstring,
}

pub struct LoadedWordSearch {
    text: String,
    lowercase: String,
    pinyin: Option<PinyinSearch>,
}

impl LoadedWordSearch {
    pub fn new(text: &str) -> Self {
        let text = text.trim();
        Self {
            text: text.to_owned(),
            lowercase: text.to_lowercase(),
            pinyin: PinyinSearch::parse(text),
        }
    }

    pub fn matches(&self, word: &Word) -> bool {
        self.text.is_empty() || self.match_rank(word).is_some()
    }

    pub fn rank(&self, words: &mut [Word]) {
        words.sort_by_cached_key(|word| {
            let rank = self.match_rank(word);
            (
                rank.is_none(),
                rank,
                word.frequency.is_none(),
                word.frequency,
                word.id.as_i32(),
            )
        });
    }

    fn match_rank(&self, word: &Word) -> Option<MatchRank> {
        let query = self.text.as_str();
        let simplified = word.simplified.as_str();
        let traditional = word.traditional.as_deref().unwrap_or_default();
        if query == simplified || query == traditional {
            return Some(MatchRank::WrittenExact);
        }
        if let Some(rank) = self.pinyin.as_ref().and_then(|search| {
            search.match_rank(word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin))
        }) {
            return Some(MatchRank::Pronunciation(rank));
        }
        if simplified.starts_with(query) || traditional.starts_with(query) {
            return Some(MatchRank::WrittenPrefix);
        }
        if simplified.contains(query) || traditional.contains(query) {
            return Some(MatchRank::WrittenSubsequence);
        }
        word.english.as_deref().and_then(|meaning| self.meaning_rank(meaning))
    }

    fn meaning_rank(&self, meaning: &str) -> Option<MatchRank> {
        let meaning = meaning.to_lowercase();
        let query = self.lowercase.as_str();
        let glosses = meaning.split(['|', ';']).map(str::trim);
        if glosses.clone().any(|gloss| gloss == query) {
            Some(MatchRank::MeaningExact)
        } else if glosses.clone().any(|gloss| gloss.starts_with(query)) {
            Some(MatchRank::MeaningPrefix)
        } else if meaning.contains(query) {
            Some(MatchRank::MeaningSubstring)
        } else {
            None
        }
    }
}
