//! Optional synthetic repeated practice. The scenario date is the only clock.
use std::{collections::BTreeMap, ops::RangeInclusive};

use crate::{
    catalog::{ActivityDistribution, GrammarPolicy, RadicalPolicy},
    error::ScenarioBuildError,
    random::SimulationRng,
    scenario::{LearningSubject, SimulatedAttempt},
};

const MAX_PRACTICE_DAYS: usize = 24;
pub(super) const MAX_CONTEXTS_PER_DAY: usize = 20;
pub(super) const MAX_ATTEMPTS_PER_ITEM: usize = MAX_PRACTICE_DAYS * MAX_CONTEXTS_PER_DAY;
pub(super) const SESSION_ATTEMPT_LIMIT: usize = 128;

struct Familiarity {
    confidence: u8,
    learning_rate: u8,
    retention_loss: u8,
    ceiling: u8,
    last_day: usize,
}

impl Familiarity {
    fn new(day: usize, rng: &mut SimulationRng) -> Self {
        Self {
            confidence: 15 + rng.bound(36) as u8,
            learning_rate: 2 + rng.bound(7) as u8,
            retention_loss: 1 + rng.bound(5) as u8,
            ceiling: 86 + rng.bound(14) as u8,
            last_day: day,
        }
    }

    fn practice(&mut self, day: usize, rng: &mut SimulationRng) -> bool {
        let loss = day
            .saturating_sub(self.last_day)
            .saturating_mul(usize::from(self.retention_loss))
            .min(100) as u8;
        self.confidence = self.confidence.saturating_sub(loss).max(5);
        let correct = rng.range(100) < u64::from(self.confidence);
        // Corrective feedback still teaches, even when retrieval fails.
        let gain = if correct {
            self.learning_rate
        } else {
            (self.learning_rate / 2).max(1)
        };
        self.confidence = self.confidence.saturating_add(gain).min(self.ceiling);
        self.last_day = day;
        correct
    }
}

pub(super) fn schedule(
    events: &mut BTreeMap<(usize, usize), Vec<SimulatedAttempt>>,
    distribution: &ActivityDistribution,
    rng: &mut SimulationRng,
    subject: LearningSubject,
    item_index: usize,
    days: usize,
    revisit_days: RangeInclusive<u8>,
) -> Result<(), ScenarioBuildError> {
    // Spread introductions through the first half of the scenario; retain a
    // variable number of practice days and gaps for each independent item.
    let mut day = rng.bound((days / 2).max(1));
    let visits = 12 + rng.bound(MAX_PRACTICE_DAYS - 12 + 1);
    let mut memory = Familiarity::new(day, rng);
    for _ in 0..visits {
        if day >= days.saturating_sub(1) {
            break;
        }
        let attempts = 10 + rng.bound(MAX_CONTEXTS_PER_DAY - 10 + 1);
        for context in 0..attempts {
            let exercise = match subject {
                LearningSubject::Vocabulary | LearningSubject::Hanzi => {
                    Some(distribution.choose_recognition(rng.next()))
                }
                LearningSubject::Grammar => distribution.choose_for::<GrammarPolicy>(rng.next()),
                LearningSubject::Radical => distribution.choose_for::<RadicalPolicy>(rng.next()),
            }
            .ok_or(ScenarioBuildError::NoAvailableExercise {
                subject: subject.label(),
            })?;
            // Contexts are synthetic fixtures, not validated linguistic prompts.
            // Slot order preserves the learner's intra-day assessment sequence.
            let slot = context * 3 / attempts;
            events
                .entry((day, slot))
                .or_default()
                .push(SimulatedAttempt {
                    subject,
                    item_index,
                    exercise_id: exercise.slug(),
                    correct: memory.practice(day, rng),
                    qualifying_recognition: false,
                    synthetic_context: Some(context as u16),
                });
        }
        day += usize::from(*revisit_days.start())
            + rng.bound(usize::from(*revisit_days.end() - *revisit_days.start()) + 1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::RandomDomain;

    #[test]
    fn feedback_builds_familiarity_and_gaps_reduce_it() {
        let mut rng = SimulationRng::seeded(7, RandomDomain::RepeatedPractice);
        let mut memory = Familiarity::new(0, &mut rng);
        let initial = memory.confidence;
        for _ in 0..20 {
            memory.practice(0, &mut rng);
        }
        assert!(memory.confidence > initial);
        let learned = memory.confidence;
        memory.practice(100, &mut rng);
        assert!(memory.confidence < learned);
    }
}
