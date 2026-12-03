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

