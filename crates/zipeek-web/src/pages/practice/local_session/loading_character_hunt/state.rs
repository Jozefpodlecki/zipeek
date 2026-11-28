use std::{collections::HashMap, rc::Rc};

use yew::Reducible;
use zipeek_core::Word;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HuntTarget {
    pub hanzi: String,
    pub pinyin: String,
    pub meaning: String,
}

impl HuntTarget {
    fn from_word(word: Word) -> Option<Self> {
        let hanzi = word.simplified.trim();
        let pinyin = word.pinyin.trim();
        let meaning = word.english.as_deref()?.split('|').next()?.trim();
        if hanzi.chars().count() != 1 || pinyin.is_empty() || meaning.is_empty() {
            return None;
        }
        Some(Self {
            hanzi: hanzi.to_owned(),
            pinyin: pinyin.to_owned(),
            meaning: meaning.to_owned(),
        })
    }
}

pub(super) fn targets_from_words(words: Vec<Word>) -> Vec<HuntTarget> {
    let mut result = Vec::new();
    for word in words {
        if let Some(target) = HuntTarget::from_word(word) {
            if !result
                .iter()
                .any(|existing: &HuntTarget| existing.hanzi == target.hanzi)
            {
                result.push(target);
            }
        }
        if result.len() == 12 {
            break;
        }
    }
    result
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum HuntLoad {
    Loading,
    Ready(Vec<HuntTarget>),
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HuntState {
    pub vocabulary: HashMap<String, String>,
    pub load: HuntLoad,
    pub round: usize,
    pub incorrect_tile: Option<usize>,
}

impl Default for HuntState {
    fn default() -> Self {
        Self {
            vocabulary: HashMap::new(),
            load: HuntLoad::Loading,
            round: 0,
            incorrect_tile: None,
        }
    }
}

pub(super) enum HuntAction {
    Begin(HashMap<String, String>),
    Loaded {
        vocabulary: HashMap<String, String>,
        result: Result<Vec<HuntTarget>, String>,
    },
    Select(usize),
}

impl Reducible for HuntState {
    type Action = HuntAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            HuntAction::Begin(vocabulary) => Rc::new(Self {
                vocabulary,
                load: HuntLoad::Loading,
                round: 0,
                incorrect_tile: None,
            }),
            HuntAction::Loaded { vocabulary, result } if self.vocabulary == vocabulary => {
                let load = match result {
                    Ok(targets) if targets.len() >= 2 => HuntLoad::Ready(targets),
                    Ok(_) => HuntLoad::Failed,
                    Err(_) => HuntLoad::Failed,
                };
                Rc::new(Self {
                    vocabulary,
                    load,
                    round: 0,
                    incorrect_tile: None,
                })
            }
            HuntAction::Loaded { .. } => self,
            HuntAction::Select(index) => {
                let HuntLoad::Ready(targets) = &self.load else {
                    return self;
                };
                let Some(selected) = targets.get(index) else {
                    return self;
                };
                let target = &targets[self.round % targets.len()];
                if selected.hanzi == target.hanzi {
                    Rc::new(Self {
                        vocabulary: self.vocabulary.clone(),
                        load: self.load.clone(),
                        round: self.round.wrapping_add(1),
                        incorrect_tile: None,
                    })
                } else if self.incorrect_tile == Some(index) {
                    self
                } else {
                    Rc::new(Self {
                        vocabulary: self.vocabulary.clone(),
                        load: self.load.clone(),
                        round: self.round,
                        incorrect_tile: Some(index),
                    })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets() -> Vec<HuntTarget> {
        [("山", "shān", "mountain"), ("水", "shuǐ", "water")]
            .into_iter()
            .map(|(hanzi, pinyin, meaning)| HuntTarget {
                hanzi: hanzi.into(),
                pinyin: pinyin.into(),
                meaning: meaning.into(),
            })
            .collect()
    }

    #[test]
    fn loaded_targets_and_feedback_share_one_reducer() {
        let vocabulary = HashMap::from([("source".to_owned(), "first".to_owned())]);
        let state = Rc::new(HuntState::default())
            .reduce(HuntAction::Begin(vocabulary.clone()))
            .reduce(HuntAction::Loaded {
                vocabulary,
                result: Ok(targets()),
            })
            .reduce(HuntAction::Select(1));
        assert_eq!(state.round, 0);
        assert_eq!(state.incorrect_tile, Some(1));
        let state = state.reduce(HuntAction::Select(0));
        assert_eq!(state.round, 1);
        assert_eq!(state.incorrect_tile, None);
    }

    #[test]
    fn results_from_an_old_vocabulary_cannot_replace_new_round() {
        let old = HashMap::from([("source".to_owned(), "old".to_owned())]);
        let new = HashMap::from([("source".to_owned(), "new".to_owned())]);
        let state = Rc::new(HuntState::default())
            .reduce(HuntAction::Begin(old.clone()))
            .reduce(HuntAction::Begin(new.clone()))
            .reduce(HuntAction::Loaded {
                vocabulary: old,
                result: Ok(targets()),
            });
        assert_eq!(state.vocabulary, new);
        assert_eq!(state.load, HuntLoad::Loading);
    }

    #[test]
    fn insufficient_words_do_not_open_an_empty_board() {
        let vocabulary = HashMap::from([("source".to_owned(), "one".to_owned())]);
        let state = Rc::new(HuntState::default())
            .reduce(HuntAction::Begin(vocabulary.clone()))
            .reduce(HuntAction::Loaded {
                vocabulary,
                result: Ok(targets().into_iter().take(1).collect()),
            });
        assert!(matches!(state.load, HuntLoad::Failed));
    }
}
