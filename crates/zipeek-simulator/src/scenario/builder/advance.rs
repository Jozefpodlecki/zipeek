use chrono::Duration;

use crate::cancellation::CancellationToken;
use crate::catalog::{ActivityPolicy, GrammarPolicy, RadicalPolicy, VocabularyPolicy};
use crate::distribution::StageAllocation;
use crate::error::ScenarioBuildError;
use crate::games;
use crate::learner::LearnerMemory;
use crate::scheduling::{RecognitionScheduler, WeightedRecognitionAttempts, rehearsal};
use crate::scenario::{AdvanceOptions, AdvanceReport, LearningSubject, SimulatedActivity, SimulatedAttempt, SimulatedSession};
use super::{GenerationPhase, ScenarioBuilder};

const SESSIONS_PER_QUALIFYING_DAY: usize = 3;

impl ScenarioBuilder {
    fn schedule_observation<P: ActivityPolicy>(
        &mut self,
        subject: LearningSubject,
        item_index: usize,
        day: usize,
        slot: usize,
        correct: bool,
    ) -> Result<(), ScenarioBuildError> {
        let exercise = self
            .configuration
            .activity_distribution
            .choose_for::<P>(self.rng.next())
            .ok_or(ScenarioBuildError::NoAvailableExercise {
                subject: P::DOMAIN.label(),
            })?;
        self.events
            .entry((day, slot))
            .or_default()
            .push(SimulatedAttempt {
                subject,
                item_index,
                exercise_id: exercise.slug(),
                correct,
                qualifying_recognition: false,
                synthetic_context: None,
            });
        Ok(())
    }

    pub fn advance(
        &mut self,
        cancellation: &CancellationToken,
        options: AdvanceOptions,
    ) -> Result<AdvanceReport, ScenarioBuildError> {
        let mut performed = 0;
        while self.phase != GenerationPhase::Finished && performed < options.operation_budget.max(1) {
            cancellation.ensure_not_cancelled()?;
            let count = match self.phase {
                GenerationPhase::Vocabulary => self.configuration.vocabulary_items,
                GenerationPhase::Hanzi => self.configuration.hanzi_items,
                GenerationPhase::Radical => self.configuration.radical_items,
                GenerationPhase::Grammar => self.configuration.grammar_items,
                GenerationPhase::IncidentalVocabulary | GenerationPhase::Games => self.days,
                GenerationPhase::Finished => 0,
            };
            if self.index == count {
                self.phase = self.phase.next();
                self.index = 0;
                if self.phase == GenerationPhase::Hanzi {
                    self.rotation = self.rng.bound(self.configuration.hanzi_items.max(1));
                }
                continue;
            }
            let index = self.index;
            match self.phase {
                GenerationPhase::Vocabulary | GenerationPhase::Hanzi => {
                    self.schedule_recognition(index)?;
                }
                GenerationPhase::Radical | GenerationPhase::Grammar => {
                    self.schedule_assessments(index)?;
                }
                GenerationPhase::IncidentalVocabulary => self.schedule_incidental_vocabulary(index)?,
                GenerationPhase::Games => self.schedule_game(index),
                GenerationPhase::Finished => {}
            }
            if self.configuration.repeated_practice
                && let Some(subject) = self.phase.rehearsal_subject()
            {
                rehearsal::schedule(
                    &mut self.rehearsal_events,
                    &self.configuration.activity_distribution,
                    &mut self.rehearsal_rng,
                    subject,
                    index,
                    self.days,
                    self.configuration.revisit_min_days..=self.configuration.revisit_max_days,
                )?;
            }
            self.index += 1;
            performed += 1;
        }
        let (completed_work, total_work) = self.progress();
        Ok(AdvanceReport {
            processed: performed,
            completed_work,
            total_work,
            finished: self.phase == GenerationPhase::Finished,
        })
    }

    fn schedule_recognition(&mut self, index: usize) -> Result<(), ScenarioBuildError> {
        let (subject, distribution, total) = if self.phase == GenerationPhase::Vocabulary {
            (
                LearningSubject::Vocabulary,
                self.word_stage_counts,
                self.configuration.vocabulary_items,
            )
        } else {
            (
                LearningSubject::Hanzi,
                self.stage_counts,
                self.configuration.hanzi_items,
            )
        };
        let stage = StageAllocation::from_counts(distribution)
            .stage_for((index + self.rotation) % total.max(1))?;
        RecognitionScheduler::new(
            &mut self.recognition_rng,
            WeightedRecognitionAttempts(&self.configuration.activity_distribution),
        )
        .schedule(
            &mut self.events,
            subject,
            index,
            stage,
            self.days,
        )?;
        Ok(())
    }

    fn schedule_assessments(&mut self, index: usize) -> Result<(), ScenarioBuildError> {
        let observations = 1 + self.rng.bound(5);
        let first_day = self.rng.bound(self.days.saturating_sub(16).max(1));
        let mut memory = LearnerMemory::default();
        for exposure in 0..observations {
            let day = (first_day + exposure * 3 + self.rng.bound(3)).min(self.days - 1);
            let slot = self.rng.bound(SESSIONS_PER_QUALIFYING_DAY);
            let correct = memory.practice(day, &mut self.rng);
            if self.phase == GenerationPhase::Radical {
                self.schedule_observation::<RadicalPolicy>(
                    LearningSubject::Radical,
                    index,
                    day,
                    slot,
                    correct,
                )?;
            } else {
                self.schedule_observation::<GrammarPolicy>(
                    LearningSubject::Grammar,
                    index,
                    day,
                    slot,
                    correct,
                )?;
            }
        }
        Ok(())
    }

    fn schedule_incidental_vocabulary(&mut self, index: usize) -> Result<(), ScenarioBuildError> {
        if self.configuration.vocabulary_items > 0 && self.rng.bound(4) == 0 {
            let slot = self.rng.bound(SESSIONS_PER_QUALIFYING_DAY);
            let item_index = self.rng.bound(self.configuration.vocabulary_items);
            self.schedule_observation::<VocabularyPolicy>(
                LearningSubject::Vocabulary,
                item_index,
                index,
                slot,
                true,
            )?;
        }
        Ok(())
    }

    fn schedule_game(&mut self, index: usize) {
        if self.game_rng.bound(4) == 0 {
            let game = self
                .configuration
                .activity_distribution
                .choose_game(self.game_rng.next());
            if let Some(game) = game {
                let exposure = *self.game_exposure.get(&game).unwrap_or(&0);
                let result = games::simulate(game, &mut self.game_rng, exposure);
                *self.game_exposure.entry(game).or_default() += 1;
                self.sessions.push(SimulatedSession {
                    completed_at: self.earliest
                        + Duration::days(index as i64)
                        + Duration::hours(11 + self.game_rng.bound(9) as i64),
                    activity: SimulatedActivity::Game(result),
                });
                self.game_visits += 1;
            }
        }
    }
}
