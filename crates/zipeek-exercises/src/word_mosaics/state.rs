use super::tiles::{MosaicChoice, MosaicTile, choose_tile};
use std::iter::once;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MosaicState {
    pub selected: Option<usize>,
    pub matched: BTreeSet<usize>,
    pub incorrect: Vec<usize>,
    pub inspected: Option<usize>,
    pub mistakes: u32,
    pub pair_mistakes: BTreeMap<usize, u32>,
}

pub enum MosaicAction {
    Reset,
    Select {
        index: usize,
        tiles: Vec<MosaicTile>,
    },
}

impl MosaicState {
    pub fn transition(&self, action: MosaicAction) -> Self {
        match action {
            MosaicAction::Reset => Self::default(),
            MosaicAction::Select { index, tiles } => {
                let mut next = self.clone();
                next.incorrect.clear();
                next.inspected = Some(index);
                match choose_tile(&tiles, &self.matched, self.selected, index) {
                    MosaicChoice::Selected(index) => next.selected = Some(index),
                    MosaicChoice::Deselected => next.selected = None,
                    MosaicChoice::Matched(pair) => {
                        next.matched.insert(pair);
                        next.selected = None;
                    }
                    MosaicChoice::Incorrect => {
                        next.mistakes = next.mistakes.saturating_add(1);
                        let left = self.selected.and_then(|selected| tiles.get(selected));
                        let right = tiles.get(index);
                        if let (Some(left), Some(right)) = (left, right) {
                            for pair in [left.pair, right.pair] {
                                let count = next.pair_mistakes.entry(pair).or_default();
                                *count = count.saturating_add(1);
                            }
                        }
                        next.selected = None;
                        next.incorrect = self.selected.into_iter().chain(once(index)).collect();
                    }
                    MosaicChoice::Unavailable => {}
                }
                next
            }
        }
    }
}
