use std::iter;
use std::rc::Rc;
use zipeek_core::{HskLevel, HskSystem, Word};

use super::config::{PairCount, Source};
use super::round::{Candidate, candidates, supports};

#[derive(Clone, PartialEq)]
pub enum CatalogueStatus {
    Loading,
    Ready(Rc<Vec<Word>>),
    Failed(String),
}

#[derive(Clone, PartialEq)]
struct SourceCoverage {
    source: Source,
    pool: Rc<Vec<Candidate>>,
    maximum: usize,
}

#[derive(Clone, Default, PartialEq)]
pub struct Coverage {
    sources: Vec<SourceCoverage>,
}

impl Coverage {
    pub fn new(dictionary: &[Word]) -> Self {
        let sources = iter::once(Source::Curated)
            .chain(
                HskSystem::ALL
                    .into_iter()
                    .flat_map(|system| system.levels().iter().copied().map(Source::Hsk)),
            )
            .map(|source| {
                let pool = Rc::new(candidates(dictionary, source));
                let maximum = PairCount::ALL
                    .into_iter()
                    .rev()
                    .find(|size| supports(&pool, size.count()))
                    .map_or(0, PairCount::count);
                SourceCoverage {
                    source,
                    pool,
                    maximum,
                }
            })
            .collect();
        Self { sources }
    }

    pub fn allows(&self, source: Source, count: PairCount) -> bool {
        self.sources
            .iter()
            .any(|entry| entry.source == source && entry.maximum >= count.count())
    }

    pub fn pool(&self, source: Source, count: PairCount) -> Option<Rc<Vec<Candidate>>> {
        self.sources
            .iter()
            .find(|entry| entry.source == source && entry.maximum >= count.count())
            .map(|entry| entry.pool.clone())
    }

    pub fn first_level(&self, system: HskSystem, count: PairCount) -> HskLevel {
        system
            .levels()
            .iter()
            .copied()
            .find(|level| self.allows(Source::Hsk(*level), count))
            .or_else(|| {
                system
                    .levels()
                    .iter()
                    .copied()
                    .find(|level| self.allows(Source::Hsk(*level), PairCount::Four))
            })
            .unwrap_or(system.levels()[0])
    }

    pub fn maximum(&self, source: Source) -> usize {
        self.sources
            .iter()
            .find(|entry| entry.source == source)
            .map_or(0, |entry| entry.maximum)
    }
}
