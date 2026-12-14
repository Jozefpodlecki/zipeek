use std::collections::BTreeSet;
use zipeek_core::Word;

const QUERY_LIMIT: usize = 128;
pub const WORD_SET_LOOKUP_PAGE_SIZE: u32 = 5;

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct WordSetLookupRequest {
    text: String,
    offset: u32,
    revision: u64,
}

pub enum WordSetLookupAction {
    Search(String),
    Previous,
    Next,
    Retry,
}

impl WordSetLookupRequest {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn offset(&self) -> u32 {
        self.offset
    }

    pub fn accepts(&self, response: &Self) -> bool {
        self == response
    }

    pub fn matching_members<'a>(&self, words: &'a [Word]) -> Vec<&'a Word> {
        let needle = self.text.trim().to_lowercase();
        words.iter().filter(|word| {
            needle.is_empty()
                || word.simplified.contains(&needle)
                || word.traditional.as_ref().is_some_and(|text| text.contains(&needle))
                || word.pinyin.to_lowercase().contains(&needle)
                || word.pinyin_numeric.as_ref().is_some_and(|text| text.to_lowercase().contains(&needle))
                || word.english.as_ref().is_some_and(|text| text.to_lowercase().contains(&needle))
        }).collect()
    }

    pub fn group_suggestions<'a>(
        &self,
        member_ids: &[i32],
        members: &'a [Word],
        dictionary: impl IntoIterator<Item = &'a Word>,
        member_limit: usize,
    ) -> WordSetLookupSuggestions<'a> {
        let mut seen = BTreeSet::new();
        let mut included = Vec::new();
        let mut available = Vec::new();
        for word in self.matching_members(members).into_iter().take(member_limit) {
            if member_ids.binary_search(&word.id.as_i32()).is_ok() && seen.insert(word.id) {
                included.push(word);
            }
        }
        for word in dictionary {
            if !seen.insert(word.id) {
                continue;
            }
            if member_ids.binary_search(&word.id.as_i32()).is_ok() {
                included.push(word);
            } else {
                available.push(word);
            }
        }
        WordSetLookupSuggestions { included, available }
    }

    pub fn apply(&mut self, action: WordSetLookupAction) -> bool {
        let changed = match action {
            WordSetLookupAction::Search(text) => {
                let text: String = text.chars().take(QUERY_LIMIT).collect();
                if self.text == text && self.offset == 0 {
                    false
                } else {
                    self.text = text;
                    self.offset = 0;
                    true
                }
            }
            WordSetLookupAction::Previous => {
                let next = self.offset.saturating_sub(WORD_SET_LOOKUP_PAGE_SIZE);
                let changed = self.offset != next;
                self.offset = next;
                changed
            }
            WordSetLookupAction::Next => {
                let next = self.offset.checked_add(WORD_SET_LOOKUP_PAGE_SIZE);
                if let Some(next) = next {
                    self.offset = next;
                    true
                } else {
                    false
                }
            }
            WordSetLookupAction::Retry => true,
        };
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
        changed
    }
}

pub struct WordSetLookupSuggestions<'a> {
    pub included: Vec<&'a Word>,
    pub available: Vec<&'a Word>,
}

#[cfg(test)]
mod tests {
    use super::{WordSetLookupAction, WordSetLookupRequest, WORD_SET_LOOKUP_PAGE_SIZE};
    use zipeek_core::{Word, WordId};

    fn word(id: i64, hanzi: &str) -> Word {
        Word {
            id: WordId::try_from(id).unwrap(),
            simplified: hanzi.into(),
            traditional: Some("語言".into()),
            pinyin: "yǔyán".into(),
            pinyin_numeric: Some("yu3 yan2".into()),
            english: Some("Language".into()),
            part_of_speech: Vec::new(),
            hsk2_level: None,
            hsk3_level: None,
            frequency: None,
        }
    }

    #[test]
    fn grouping_uses_exact_dictionary_identity_not_spelling() {
        let mut request = WordSetLookupRequest::default();
        request.apply(WordSetLookupAction::Search("语言".into()));
        let members = vec![word(1, "语言"), word(3, "语言学")];
        let dictionary = vec![word(1, "语言"), word(2, "语言"), word(3, "语言学")];
        let groups = request.group_suggestions(&[1, 3], &members, &dictionary, 1);
        assert_eq!(groups.included.iter().map(|word| word.id.as_i32()).collect::<Vec<_>>(), vec![1, 3]);
        assert_eq!(groups.available.iter().map(|word| word.id.as_i32()).collect::<Vec<_>>(), vec![2]);
    }

    #[test]
    fn local_members_match_traditional_numeric_and_english() {
        let mut request = WordSetLookupRequest::default();
        let members = vec![word(1, "语言")];
        for query in ["語言", "yu3", "LANGUAGE", "yǔyán", "语言"] {
            request.apply(WordSetLookupAction::Search(query.into()));
            assert_eq!(request.matching_members(&members).len(), 1);
        }
        request.apply(WordSetLookupAction::Search("unrelated".into()));
        assert!(request.matching_members(&members).is_empty());
    }

    #[test]
    fn search_limits_characters_and_resets_page() {
        let mut request = WordSetLookupRequest::default();
        assert!(!request.apply(WordSetLookupAction::Previous));
        assert!(request.apply(WordSetLookupAction::Search("学".repeat(150))));
        assert_eq!(request.text().chars().count(), 128);
        assert!(request.apply(WordSetLookupAction::Next));
        assert_eq!(request.offset(), WORD_SET_LOOKUP_PAGE_SIZE);
        assert!(request.apply(WordSetLookupAction::Search("学校".into())));
        assert_eq!(request.offset(), 0);
    }

    #[test]
    fn retry_and_returning_to_same_query_reject_earlier_results() {
        let mut request = WordSetLookupRequest::default();
        request.apply(WordSetLookupAction::Search("学".into()));
        let first = request.clone();
        request.apply(WordSetLookupAction::Search("学校".into()));
        request.apply(WordSetLookupAction::Search("学".into()));
        assert!(!request.accepts(&first));
        let current = request.clone();
        assert!(request.accepts(&current));
        assert!(!request.apply(WordSetLookupAction::Search("学".into())));
        assert!(request.accepts(&current));
        assert!(request.apply(WordSetLookupAction::Retry));
        assert!(!request.accepts(&current));
    }
}
