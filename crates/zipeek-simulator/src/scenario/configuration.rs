use crate::catalog::{ActivityDistribution, ActivityPolicy, GrammarPolicy, RadicalPolicy};
use crate::distribution::StageDistribution;
use crate::error::ScenarioConfigError;
use crate::scheduling::{QUALIFYING_SESSIONS, rehearsal};

const MAX_ITEMS: usize = 10_000;
const MAX_EVENTS: usize = 1_500_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenarioConfiguration {
    pub seed: u64,
    pub repeated_practice: bool,
    pub session_spacing_hours: u8,
    pub practice_duration_minutes: u8,
    pub revisit_min_days: u8,
    pub revisit_max_days: u8,
    pub months: u8,
    pub vocabulary_items: usize,
    pub hanzi_items: usize,
    pub radical_items: usize,
    pub grammar_items: usize,
    pub stage_weights: [u8; 7],
    pub activity_distribution: ActivityDistribution,
}

impl Default for ScenarioConfiguration {
    fn default() -> Self {
        Self {
            seed: 0x711_2026,
            repeated_practice: false,
            session_spacing_hours: 6,
            practice_duration_minutes: 0,
            revisit_min_days: 1,
            revisit_max_days: 4,
            months: 4,
            vocabulary_items: 400,
            hanzi_items: 300,
            radical_items: 60,
            grammar_items: 45,
            stage_weights: [15, 15, 15, 15, 15, 15, 10],
            activity_distribution: ActivityDistribution::default(),
        }
    }
}

impl ScenarioConfiguration {
    pub fn validate(self) -> Result<(), ScenarioConfigError> {
        self.activity_distribution.validate()?;
        if !(2..=6).contains(&self.session_spacing_hours)
            || self.practice_duration_minutes > 60
            || !(1..=14).contains(&self.revisit_min_days)
            || !(self.revisit_min_days..=14).contains(&self.revisit_max_days)
        {
            return Err(ScenarioConfigError::InvalidTiming);
        }
        if self.radical_items > 0 && !self.activity_distribution.supports::<RadicalPolicy>() {
            return Err(ScenarioConfigError::NoExercisesForSubject {
                subject: RadicalPolicy::DOMAIN.label(),
            });
        }
        if self.grammar_items > 0 && !self.activity_distribution.supports::<GrammarPolicy>() {
            return Err(ScenarioConfigError::NoExercisesForSubject {
                subject: GrammarPolicy::DOMAIN.label(),
            });
        }
        if self.vocabulary_items + self.hanzi_items > 0
            && self.activity_distribution.recognition_weight() == 0
        {
            return Err(ScenarioConfigError::RecognitionDisabled);
        }
        if !(1..=6).contains(&self.months) {
            return Err(ScenarioConfigError::InvalidMonths {
                months: self.months,
            });
        }
        StageDistribution::new(self.stage_weights)?;
        if self.vocabulary_items > MAX_ITEMS || self.hanzi_items > MAX_ITEMS {
            let (subject, requested) = if self.vocabulary_items > MAX_ITEMS {
                ("Vocabulary", self.vocabulary_items)
            } else {
                ("Hanzi", self.hanzi_items)
            };
            return Err(ScenarioConfigError::TargetTooLarge {
                subject,
                requested,
                maximum: MAX_ITEMS,
            });
        }
        if self.radical_items > 214 || self.grammar_items > MAX_ITEMS {
            let (subject, requested, maximum) = if self.radical_items > 214 {
                ("Radical", self.radical_items, 214)
            } else {
                ("Grammar", self.grammar_items, MAX_ITEMS)
            };
            return Err(ScenarioConfigError::TargetTooLarge {
                subject,
                requested,
                maximum,
            });
        }
        let qualifying_days = usize::from(self.months) * 30;
        let predicted_events = (self.vocabulary_items + self.hanzi_items)
            .checked_mul(7 * QUALIFYING_SESSIONS)
            .and_then(|value| value.checked_add((self.radical_items + self.grammar_items) * 5))
            .ok_or(ScenarioConfigError::EventLimitExceeded)?;
        let predicted_events = if self.repeated_practice {
            // Include legacy preparatory rehearsals and incidental vocabulary
            // events as well as the maximum optional repeated-practice volume.
            predicted_events
                .checked_add(9 * (self.vocabulary_items + self.hanzi_items) + qualifying_days)
                .and_then(|value| {
                    value.checked_add(
                        (self.vocabulary_items
                            + self.hanzi_items
                            + self.radical_items
                            + self.grammar_items)
                            .checked_mul(rehearsal::MAX_ATTEMPTS_PER_ITEM.min(
                                qualifying_days.div_ceil(usize::from(self.revisit_min_days))
                                    * rehearsal::MAX_CONTEXTS_PER_DAY,
                            ))?,
                    )
                })
                .ok_or(ScenarioConfigError::EventLimitExceeded)?
        } else {
            predicted_events
        };
        if qualifying_days < 7 || predicted_events > MAX_EVENTS {
            return Err(ScenarioConfigError::EventLimitExceeded);
        }
        Ok(())
    }
}
