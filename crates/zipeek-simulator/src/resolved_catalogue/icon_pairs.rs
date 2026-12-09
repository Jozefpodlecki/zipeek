use std::collections::BTreeSet;
use zipeek_core::practice::fnv1a64;
use zipeek_pedagogy::learning::games::{GameResult, IconPairsResult};
use zipeek_pedagogy::learning::recorded_games::{
    IconPairObservation, IconPairOutcome, RecordedGameDetails, RecordedGameResult,
};

use super::CatalogueError;

const MAX_SYNTHETIC_PAIRS: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconPairIdentity {
    pub icon_key: &'static str,
    pub hanzi: &'static str,
    pub pinyin: &'static str,
}

pub(super) struct IconPairCatalogue(Vec<IconPairIdentity>);

impl IconPairCatalogue {
    pub fn prepare(mut catalogue: Vec<IconPairIdentity>) -> Result<Self, CatalogueError> {
        catalogue.sort_by_key(|word| (word.icon_key, word.hanzi, word.pinyin));
        let mut words = BTreeSet::new();
        let mut icons = BTreeSet::new();
        catalogue.retain(|word| {
            if word.hanzi.is_empty()
                || word.pinyin.is_empty()
                || word.icon_key.is_empty()
                || words.contains(word.hanzi)
                || icons.contains(word.icon_key)
            {
                return false;
            }
            words.insert(word.hanzi);
            icons.insert(word.icon_key);
            true
        });
        if catalogue.len() < MAX_SYNTHETIC_PAIRS {
            return Err(CatalogueError::InsufficientItems {
                subject: "icon pairs",
                available: catalogue.len(),
                requested: MAX_SYNTHETIC_PAIRS,
            });
        }
        Ok(Self(catalogue))
    }

    pub fn resolve(
        &self,
        seed: u64,
        sequence: usize,
        result: &IconPairsResult,
    ) -> Result<GameResult, String> {
        let mut selected = BTreeSet::new();
        let mut pairs = Vec::with_capacity(result.rounds.len());
        if !(6..=MAX_SYNTHETIC_PAIRS).contains(&result.rounds.len()) {
            return Err("Invalid synthetic Icon Pairs size".into());
        }
        for (index, round) in result.rounds.iter().enumerate() {
            let hash = fnv1a64(&format!(
                "sim-icon-pairs:{seed:016x}:{sequence}:{index}:{}",
                round.icon_index
            ));
            let start = (hash % self.0.len() as u64) as usize;
            let position = (0..self.0.len())
                .map(|offset| (start + offset) % self.0.len())
                .find(|position| selected.insert(*position))
                .ok_or("Synthetic Icon Pairs catalogue exhausted")?;
            let word = self.0[position];
            let outcome = if !round.outcome.correct {
                IconPairOutcome::Failed
            } else if round.outcome.hints_used > 0 {
                IconPairOutcome::Assisted
            } else {
                IconPairOutcome::Matched
            };
            pairs.push(IconPairObservation {
                hanzi: word.hanzi.into(),
                pinyin: word.pinyin.into(),
                icon_key: word.icon_key.into(),
                dictionary_id: None,
                outcome,
                mistakes: usize::from(round.outcome.failed_attempts),
            });
        }
        let resolved = GameResult::Recorded(RecordedGameResult {
            summary: result.summary.clone(),
            details: RecordedGameDetails::SimulatedIconPairsObservations { pairs },
        });
        if !resolved.is_valid() {
            return Err("Invalid resolved synthetic Icon Pairs evidence".into());
        }
        Ok(resolved)
    }
}
