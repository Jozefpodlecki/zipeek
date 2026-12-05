use super::super::mosaic::{MosaicChoice, MosaicTile, choose_tile};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use yew::prelude::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MosaicState {
    pub(super) selected: Option<usize>,
    pub(super) matched: BTreeSet<usize>,
    pub(super) incorrect: Vec<usize>,
    pub(super) inspected: Option<usize>,
    pub(super) mistakes: u32,
    pub(super) pair_mistakes: BTreeMap<usize, u32>,
}

pub enum MosaicAction {
    Reset,
    Select {
        index: usize,
        tiles: Vec<MosaicTile>,
    },
}

impl Reducible for MosaicState {
    type Action = MosaicAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            MosaicAction::Reset => Rc::new(Self::default()),
            MosaicAction::Select { index, tiles } => {
                let mut next = (*self).clone();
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
                        next.incorrect = self
                            .selected
                            .into_iter()
                            .chain(std::iter::once(index))
                            .collect();
                    }
                    MosaicChoice::Unavailable => {}
                }
                Rc::new(next)
            }
        }
    }
}
