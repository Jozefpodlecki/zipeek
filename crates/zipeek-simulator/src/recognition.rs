use std::collections::BTreeMap;

use crate::{
    catalog::{ActivityDistribution, Exercise},
    error::ScenarioBuildError,
    learner::LearnerMemory,
    projection::QUALIFYING_SESSION_CREDITS,
    random::SimulationRng,
    scenario::{LearningSubject, SimulatedAttempt},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecognitionOutcome {
    Qualifying,
    InitialMiss,
    RehearsalSuccess,
}

pub trait RecognitionAttemptSimulator {
    fn attempt(
        &self,
        rng: &mut SimulationRng,
        subject: LearningSubject,
        item_index: usize,
        outcome: RecognitionOutcome,
    ) -> SimulatedAttempt;
}

pub struct WeightedRecognitionAttempts<'a>(pub &'a ActivityDistribution);

impl RecognitionAttemptSimulator for WeightedRecognitionAttempts<'_> {
    fn attempt(
        &self,
        rng: &mut SimulationRng,
        subject: LearningSubject,
        item_index: usize,
        outcome: RecognitionOutcome,
    ) -> SimulatedAttempt {
        let exercise: Exercise = self.0.choose_recognition(rng.next());
        SimulatedAttempt {
            subject,
            item_index,
            exercise_id: exercise.slug(),
            correct: matches!(
                outcome,
                RecognitionOutcome::Qualifying | RecognitionOutcome::RehearsalSuccess
            ),
            qualifying_recognition: outcome == RecognitionOutcome::Qualifying,
            synthetic_context: None,
        }
    }
}

pub struct RecognitionScheduler<'a, A: RecognitionAttemptSimulator> {
    rng: &'a mut SimulationRng,
    attempts: A,
}

impl<'a, A: RecognitionAttemptSimulator> RecognitionScheduler<'a, A> {
    pub fn new(rng: &'a mut SimulationRng, attempts: A) -> Self {
        Self { rng, attempts }
    }

    pub fn schedule(
        &mut self,
        events: &mut BTreeMap<(usize, usize), Vec<SimulatedAttempt>>,
        subject: LearningSubject,
        item_index: usize,
        stage: usize,
        days: usize,
    ) -> Result<(), ScenarioBuildError> {
        if !(1..=7).contains(&stage) || days < stage {
            return Err(ScenarioBuildError::InvalidRecognitionStreak);
        }
        let first_day = if stage == 7 {
            self.rng.bound(days - 6)
        } else {
            days - stage
        };
        let mut memory = LearnerMemory::default();
        if first_day > 0 {
            let preparation_days = first_day.min(1 + self.rng.bound(3));
            for day in first_day - preparation_days..first_day {
                let slot = self.rng.bound(3);
                let rehearsals = 1 + self.rng.bound(3);
                for _ in 0..rehearsals {
                    let correct = memory.practice(day, self.rng);
                    let outcome = if correct {
                        RecognitionOutcome::RehearsalSuccess
                    } else {
                        RecognitionOutcome::InitialMiss
                    };
                    events.entry((day, slot)).or_default().push(
                        self.attempts
                            .attempt(self.rng, subject, item_index, outcome),
                    );
                }
            }
        }
        for offset in 0..stage {
            let day = first_day + offset;
            for (slot, successes) in QUALIFYING_SESSION_CREDITS.into_iter().enumerate() {
                let session = events.entry((day, slot)).or_default();
                for _ in 0..successes {
                    memory.observe(day, true);
                    session.push(self.attempts.attempt(
                        self.rng,
                        subject,
                        item_index,
                        RecognitionOutcome::Qualifying,
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::RandomDomain;

    #[test]
    fn seven_qualifying_days_have_exact_credits() {
        let configuration = ActivityDistribution::default();
        let mut rng = SimulationRng::seeded(19, RandomDomain::Recognition);
        let mut scheduler =
            RecognitionScheduler::new(&mut rng, WeightedRecognitionAttempts(&configuration));
        let mut events = BTreeMap::new();
        scheduler
            .schedule(&mut events, LearningSubject::Hanzi, 2, 7, 120)
            .unwrap();
        let qualifying = events
            .values()
            .flatten()
            .filter(|a| a.qualifying_recognition)
            .count();
        assert_eq!(qualifying, 70);
        assert!(
            events
                .values()
                .flatten()
                .filter(|a| a.qualifying_recognition)
                .all(|a| a.correct
                    && Exercise::from_slug(a.exercise_id)
                        .unwrap()
                        .can_credit_recognition())
        );
    }

    #[test]
    fn preparation_attempts_do_not_award_recognition_days() {
        let configuration = ActivityDistribution::default();
        let mut rng = SimulationRng::seeded(19, RandomDomain::Recognition);
        let mut scheduler =
            RecognitionScheduler::new(&mut rng, WeightedRecognitionAttempts(&configuration));
        let mut events = BTreeMap::new();
        scheduler
            .schedule(&mut events, LearningSubject::Hanzi, 2, 2, 120)
            .unwrap();
        let qualifying = events
            .values()
            .flatten()
            .filter(|attempt| attempt.qualifying_recognition)
            .count();
        let rehearsal = events
            .values()
            .flatten()
            .filter(|attempt| !attempt.qualifying_recognition)
            .count();
        assert_eq!(qualifying, 20);
        assert!(rehearsal > 0);
        assert!(
            events
                .values()
                .flatten()
                .filter(|attempt| !attempt.qualifying_recognition)
                .all(|attempt| Exercise::from_slug(attempt.exercise_id)
                    .is_some_and(Exercise::can_credit_recognition))
        );
    }

    #[test]
    fn impossible_stage_fails_without_events() {
        let config = ActivityDistribution::default();
        let mut rng = SimulationRng::seeded(19, RandomDomain::Recognition);
        let mut scheduler =
            RecognitionScheduler::new(&mut rng, WeightedRecognitionAttempts(&config));
        let mut events = BTreeMap::new();
        assert_eq!(
            scheduler.schedule(&mut events, LearningSubject::Vocabulary, 0, 7, 3),
            Err(ScenarioBuildError::InvalidRecognitionStreak)
        );
        assert!(events.is_empty());
    }
}
