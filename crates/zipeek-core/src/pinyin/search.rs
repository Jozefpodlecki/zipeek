use std::mem::take;
use super::normalize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PinyinMatch {
    Exact,
    Prefix,
    Subsequence,
    Completion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchSyllable {
    spelling: String,
    tone: Option<char>,
}

impl SearchSyllable {
    fn matches(&self, candidate: &Self) -> bool {
        self.spelling == candidate.spelling
            && self.tone.is_none_or(|tone| candidate.tone == Some(tone))
    }

    fn pattern(&self, completion: bool) -> String {
        let ending = match self.tone {
            Some('5') => "[05]".to_owned(),
            Some(tone) => tone.to_string(),
            None if completion => "[a-z]+[0-5]?".to_owned(),
            None => "[0-5]?".to_owned(),
        };
        format!("{}{ending}", self.spelling)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinyinSearch {
    syllables: Vec<SearchSyllable>,
}

impl PinyinSearch {
    pub fn parse(text: &str) -> Option<Self> {
        let mut syllables: Vec<SearchSyllable> = Vec::new();
        for segment in text.split(|character: char| {
            character.is_whitespace() || matches!(character, '\'' | '’' | '-')
        }) {
            if segment.is_empty() {
                continue;
            }
            let normalized = normalize(segment, true);
            let mut spelling = String::new();
            for character in normalized.chars() {
                match character {
                    'a'..='z' => spelling.push(character),
                    '0'..='5' => {
                        let tone = if character == '0' { '5' } else { character };
                        if spelling.is_empty() {
                            let previous = syllables.last_mut()?;
                            if normalized.len() != 1 || previous.tone.is_some() {
                                return None;
                            }
                            previous.tone = Some(tone);
                        } else {
                            syllables.push(SearchSyllable {
                                spelling: take(&mut spelling),
                                tone: Some(tone),
                            });
                        }
                    }
                    _ => return None,
                }
            }
            if !spelling.is_empty() {
                syllables.push(SearchSyllable {
                    spelling,
                    tone: None,
                });
            }
        }
        if syllables.is_empty() {
            return None;
        }
        Some(Self { syllables })
    }

    pub fn compact(&self) -> Option<&str> {
        let [syllable] = self.syllables.as_slice() else {
            return None;
        };
        syllable.tone.is_none().then_some(syllable.spelling.as_str())
    }

    pub fn sequence_pattern(&self) -> String {
        if self.compact().is_some() {
            return String::new();
        }
        self.syllables
            .iter()
            .map(|syllable| syllable.pattern(false))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn completion_pattern(&self) -> String {
        if self.compact().is_some() || self.syllables.last().is_none_or(|last| last.tone.is_some()) {
            return String::new();
        }
        let last = self.syllables.len() - 1;
        self.syllables
            .iter()
            .enumerate()
            .map(|(index, syllable)| syllable.pattern(index == last))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn match_rank(&self, reading: &str) -> Option<PinyinMatch> {
        let candidate = Self::parse(reading)?;
        if let Some(query) = self.compact() {
            let plain: String = candidate.syllables.iter().map(|syllable| syllable.spelling.as_str()).collect();
            return if plain == query {
                Some(PinyinMatch::Exact)
            } else if plain.starts_with(query) {
                Some(PinyinMatch::Prefix)
            } else if plain.contains(query) {
                Some(PinyinMatch::Subsequence)
            } else {
                None
            };
        }
        let length = self.syllables.len();
        let matches = |window: &[SearchSyllable]| {
            self.syllables.iter().zip(window).all(|(query, candidate)| query.matches(candidate))
        };
        if candidate.syllables.len() == length && matches(&candidate.syllables) {
            return Some(PinyinMatch::Exact);
        }
        if candidate.syllables.get(..length).is_some_and(matches) {
            return Some(PinyinMatch::Prefix);
        }
        if candidate.syllables.windows(length).any(matches) {
            return Some(PinyinMatch::Subsequence);
        }
        let last = length - 1;
        if self.syllables[last].tone.is_none() && candidate.syllables.windows(length).any(|window| {
            self.syllables[..last].iter().zip(&window[..last]).all(|(query, candidate)| query.matches(candidate))
                && window[last].spelling.starts_with(&self.syllables[last].spelling)
                && window[last].spelling != self.syllables[last].spelling
        }) {
            return Some(PinyinMatch::Completion);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinyin_queries_preserve_order_boundaries_and_supplied_tones() {
        for query in ["biao ge", "BIAOGE", "biǎo gē", "biǎogē", "biao3 ge1", "biao3ge1", "biao3 ge"] {
            assert_eq!(PinyinSearch::parse(query).unwrap().match_rank("biao3 ge1"), Some(PinyinMatch::Exact), "{query}");
        }
        let search = PinyinSearch::parse("biao ge").unwrap();
        for reading in ["biao3", "ge1", "ge1 biao3", "biao3 xing2 ge1"] {
            assert_eq!(search.match_rank(reading), None, "{reading}");
        }
        assert_eq!(search.sequence_pattern(), "biao[0-5]? ge[0-5]?");
        assert_eq!(search.match_rank("biao3 ge2 hua4"), Some(PinyinMatch::Prefix));
        assert_eq!(search.match_rank("xiao3 biao3 ge1"), Some(PinyinMatch::Subsequence));
        assert_eq!(PinyinSearch::parse("biao g").unwrap().match_rank("biao3 ge1"), Some(PinyinMatch::Completion));
        assert_eq!(PinyinSearch::parse("xi an").unwrap().match_rank("xian1"), None);
        assert_eq!(PinyinSearch::parse("xi'an").unwrap().match_rank("xi1 an1"), Some(PinyinMatch::Exact));
        assert_eq!(PinyinSearch::parse("biao3ge1").unwrap().match_rank("biao3 ge2"), None);
        assert_eq!(PinyinSearch::parse("ma5").unwrap().match_rank("ma1"), None);
        assert_eq!(PinyinSearch::parse("ma0").unwrap().match_rank("ma5"), Some(PinyinMatch::Exact));
        assert_eq!(PinyinSearch::parse("ma 5").unwrap().match_rank("ma5"), Some(PinyinMatch::Exact));
        assert_eq!(PinyinSearch::parse("nǚ").unwrap().match_rank("nu:3"), Some(PinyinMatch::Exact));
        assert!(PinyinSearch::parse("表哥").is_none());
        assert!(PinyinSearch::parse("biao3ge9").is_none());
        assert!(PinyinSearch::parse("biao.*").is_none());
    }
}
