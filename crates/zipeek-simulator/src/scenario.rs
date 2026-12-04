use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};

use super::{
    cancellation::CancellationToken,
    catalog::{
        ActivityDistribution, ActivityPolicy, GrammarPolicy, RadicalPolicy, VocabularyPolicy,
    },
    distribution::{StageAllocation, StageDistribution},
    error::{ScenarioBuildError, ScenarioConfigError},
    games::{self, GameResult},
    learner::LearnerMemory,
    random::{RandomDomain, SimulationRng},
    recognition::{RecognitionScheduler, WeightedRecognitionAttempts},
};

const MAX_ITEMS: usize = 10_000;
const MAX_EVENTS: usize = 1_500_000;
const RECOGNITIONS_PER_DAY: usize = 10;
const SESSIONS_PER_QUALIFYING_DAY: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenarioConfiguration {
    pub seed: u64,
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
        if !(3..=6).contains(&self.months) {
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
            .checked_mul(7 * RECOGNITIONS_PER_DAY)
            .and_then(|value| value.checked_add((self.radical_items + self.grammar_items) * 5))
            .ok_or(ScenarioConfigError::EventLimitExceeded)?;
        if qualifying_days < 7 || predicted_events > MAX_EVENTS {
            return Err(ScenarioConfigError::EventLimitExceeded);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LearningSubject {
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
}

impl LearningSubject {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Hanzi => "hanzi",
            Self::Radical => "radical",
            Self::Grammar => "grammar",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatedAttempt {
    pub subject: LearningSubject,
    pub item_index: usize,
    pub exercise_id: &'static str,
    pub correct: bool,
    pub qualifying_recognition: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimulatedActivity {
    Practice(Vec<SimulatedAttempt>),
    Game(GameResult),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatedSession {
    pub completed_at: DateTime<Utc>,
    pub activity: SimulatedActivity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub configuration: ScenarioConfiguration,
    pub sessions: Vec<SimulatedSession>,
    pub stage_counts: [usize; 7],
    pub word_stage_counts: [usize; 7],
    pub earliest: DateTime<Utc>,
    pub latest: DateTime<Utc>,
    pub correct_recognitions: usize,
    pub failed_attempts: usize,
    pub game_visits: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceOptions {
    pub operation_budget: usize,
}

impl Default for AdvanceOptions {
    fn default() -> Self {
        Self {
            operation_budget: 24,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceReport {
    pub processed: usize,
    pub completed_work: usize,
    pub total_work: usize,
    pub finished: bool,
}

impl AdvanceReport {
    pub fn percentage(self, allocation: usize) -> usize {
        self.completed_work.saturating_mul(allocation) / self.total_work.max(1)
    }
}

pub struct ScenarioBuilder {
    configuration: ScenarioConfiguration,
    earliest: DateTime<Utc>,
    end: DateTime<Utc>,
    days: usize,
    stage_counts: [usize; 7],
    word_stage_counts: [usize; 7],
    rng: SimulationRng,
    recognition_rng: SimulationRng,
    game_rng: SimulationRng,
    events: BTreeMap<(usize, usize), Vec<SimulatedAttempt>>,
    phase: usize,
    index: usize,
    rotation: usize,
    sessions: Vec<SimulatedSession>,
    game_visits: usize,
    game_exposure: BTreeMap<super::catalog::Game, usize>,
    correct_recognitions: usize,
    failed_attempts: usize,
}

impl ScenarioBuilder {
    pub fn new(
        configuration: ScenarioConfiguration,
        end: DateTime<Utc>,
    ) -> Result<Self, ScenarioBuildError> {
        configuration.validate()?;
        let days = usize::from(configuration.months) * 30;
        let earliest = end
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .ok_or(ScenarioBuildError::InvalidStartDate)?
            .and_utc()
            - Duration::days(days as i64 - 1);
        let mut rng = SimulationRng::seeded(configuration.seed, RandomDomain::Timeline);
        let recognition_rng = SimulationRng::seeded(configuration.seed, RandomDomain::Recognition);
        let game_rng = SimulationRng::seeded(configuration.seed, RandomDomain::Games);
        let rotation = rng.bound(configuration.vocabulary_items.max(1));
        let distribution = StageDistribution::new(configuration.stage_weights)?;
        Ok(Self {
            configuration,
            earliest,
            end,
            days,
            stage_counts: distribution.allocate(configuration.hanzi_items),
            word_stage_counts: distribution.allocate(configuration.vocabulary_items),
            rng,
            recognition_rng,
            game_rng,
            events: BTreeMap::new(),
            phase: 0,
            index: 0,
            rotation,
            sessions: Vec::new(),
            game_visits: 0,
            game_exposure: BTreeMap::new(),
            correct_recognitions: 0,
            failed_attempts: 0,
        })
    }

    pub fn progress(&self) -> (usize, usize) {
        let total = self.configuration.vocabulary_items
            + self.configuration.hanzi_items
            + self.configuration.radical_items
            + self.configuration.grammar_items
            + self.days * 2
            + 1;
        let completed = match self.phase {
            0 => self.index,
            1 => self.configuration.vocabulary_items + self.index,
            2 => self.configuration.vocabulary_items + self.configuration.hanzi_items + self.index,
            3 => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.index
            }
            4 => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.configuration.grammar_items
                    + self.index
            }
            5 => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.configuration.grammar_items
                    + self.days
                    + self.index
            }
            _ => total,
        };
        (completed.min(total), total)
    }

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
            });
        Ok(())
    }

    pub fn advance(
        &mut self,
        cancellation: &CancellationToken,
        options: AdvanceOptions,
    ) -> Result<AdvanceReport, ScenarioBuildError> {
        let mut performed = 0;
        while self.phase < 6 && performed < options.operation_budget.max(1) {
            cancellation.ensure_not_cancelled()?;
            let count = match self.phase {
                0 => self.configuration.vocabulary_items,
                1 => self.configuration.hanzi_items,
                2 => self.configuration.radical_items,
                3 => self.configuration.grammar_items,
                4 | 5 => self.days,
                _ => 0,
            };
            if self.index == count {
                self.phase += 1;
                self.index = 0;
                if self.phase == 1 {
                    self.rotation = self.rng.bound(self.configuration.hanzi_items.max(1));
                }
                continue;
            }
            let index = self.index;
            match self.phase {
                0 | 1 => {
                    let (subject, distribution, total) = if self.phase == 0 {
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
                }
                2 | 3 => {
                    let observations = 1 + self.rng.bound(5);
                    let first_day = self.rng.bound(self.days.saturating_sub(16).max(1));
                    let mut memory = LearnerMemory::default();
                    for exposure in 0..observations {
                        let day = (first_day + exposure * 3 + self.rng.bound(3)).min(self.days - 1);
                        let slot = self.rng.bound(SESSIONS_PER_QUALIFYING_DAY);
                        let correct = memory.practice(day, &mut self.rng);
                        if self.phase == 2 {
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
                }
                4 => {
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
                }
                5 => {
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
                _ => {}
            }
            self.index += 1;
            performed += 1;
        }
        let (completed_work, total_work) = self.progress();
        Ok(AdvanceReport {
            processed: performed,
            completed_work,
            total_work,
            finished: self.phase == 6,
        })
    }

    pub fn finish(mut self) -> Result<Scenario, ScenarioBuildError> {
        if self.phase != 6 {
            return Err(ScenarioBuildError::Incomplete);
        }
        for ((day, slot), mut attempts) in self.events {
            for index in (1..attempts.len()).rev() {
                let selected = self.rng.bound(index + 1);
                attempts.swap(index, selected);
            }
            self.correct_recognitions += attempts
                .iter()
                .filter(|attempt| attempt.qualifying_recognition)
                .count();
            self.failed_attempts += attempts.iter().filter(|attempt| !attempt.correct).count();
            let minute_offset = if slot == 2 {
                20
            } else {
                self.rng.bound(60) as i64
            };
            self.sessions.push(SimulatedSession {
                completed_at: self.earliest
                    + Duration::days(day as i64)
                    + Duration::hours([8, 14, 20][slot])
                    + Duration::minutes(minute_offset),
                activity: SimulatedActivity::Practice(attempts),
            });
        }
        self.sessions.sort_by_key(|session| session.completed_at);
        if self
            .sessions
            .iter()
            .any(|session| session.completed_at > self.end)
        {
            return Err(ScenarioBuildError::OutsideTimeline);
        }
        let scenario = Scenario {
            configuration: self.configuration,
            sessions: self.sessions,
            stage_counts: self.stage_counts,
            word_stage_counts: self.word_stage_counts,
            earliest: self.earliest,
            latest: self.end,
            correct_recognitions: self.correct_recognitions,
            failed_attempts: self.failed_attempts,
            game_visits: self.game_visits,
        };
        verify(&scenario)?;
        Ok(scenario)
    }
}

pub fn generate(
    configuration: ScenarioConfiguration,
    end: DateTime<Utc>,
) -> Result<Scenario, ScenarioBuildError> {
    let mut builder = ScenarioBuilder::new(configuration, end)?;
    let cancellation = CancellationToken::default();
    while !builder
        .advance(
            &cancellation,
            AdvanceOptions {
                operation_budget: 256,
            },
        )?
        .finished
    {}
    builder.finish()
}

pub fn verify(scenario: &Scenario) -> Result<(), ScenarioBuildError> {
    super::projection::project(scenario).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn end() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 30, 23, 59, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn exact_targets_and_qualifying_sessions_are_verified() {
        let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
        assert_eq!(scenario.stage_counts.iter().sum::<usize>(), 300);
        assert_eq!(scenario.word_stage_counts.iter().sum::<usize>(), 400);
        assert_eq!(
            scenario.correct_recognitions,
            10 * (scenario
                .stage_counts
                .iter()
                .enumerate()
                .map(|(index, count)| (index + 1) * count)
                .sum::<usize>()
                + scenario
                    .word_stage_counts
                    .iter()
                    .enumerate()
                    .map(|(index, count)| (index + 1) * count)
                    .sum::<usize>())
        );
        verify(&scenario).unwrap();
    }

    #[test]
    fn identical_configuration_and_clock_produce_identical_history() {
        let configuration = ScenarioConfiguration::default();
        let first = generate(configuration, end()).unwrap();
        let second = generate(configuration, end()).unwrap();
        assert_eq!(first.sessions, second.sessions);
    }

    #[test]
    fn grammar_and_radical_observations_span_distinct_days() {
        let configuration = ScenarioConfiguration {
            vocabulary_items: 0,
            hanzi_items: 0,
            radical_items: 25,
            grammar_items: 25,
            ..ScenarioConfiguration::default()
        };
        let scenario = generate(configuration, end()).unwrap();
        let distinct_days = |subject, index| {
            scenario
                .sessions
                .iter()
                .filter_map(|session| {
                    let SimulatedActivity::Practice(attempts) = &session.activity else {
                        return None;
                    };
                    attempts
                        .iter()
                        .any(|attempt| attempt.subject == subject && attempt.item_index == index)
                        .then_some(session.completed_at.date_naive())
                })
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert!((0..25).any(|index| distinct_days(LearningSubject::Radical, index).len() > 1));
        assert!((0..25).any(|index| distinct_days(LearningSubject::Grammar, index).len() > 1));
        verify(&scenario).unwrap();
    }

    #[test]
    fn game_history_is_not_perturbed_by_recognition_targets() {
        let baseline = ScenarioConfiguration::default();
        let changed = ScenarioConfiguration {
            hanzi_items: 90,
            vocabulary_items: 200,
            stage_weights: [60, 20, 10, 5, 3, 1, 1],
            ..baseline
        };
        let games = |configuration| {
            generate(configuration, end())
                .unwrap()
                .sessions
                .into_iter()
                .filter(|session| matches!(session.activity, SimulatedActivity::Game(_)))
                .collect::<Vec<_>>()
        };
        assert_eq!(games(baseline), games(changed));
    }

    #[test]
    fn large_exact_target_is_not_reduced_to_a_random_approximation() {
        let configuration = ScenarioConfiguration {
            vocabulary_items: 4000,
            hanzi_items: 0,
            radical_items: 0,
            grammar_items: 0,
            stage_weights: [100, 0, 0, 0, 0, 0, 0],
            ..ScenarioConfiguration::default()
        };
        let scenario = generate(configuration, end()).unwrap();
        assert_eq!(scenario.word_stage_counts, [4000, 0, 0, 0, 0, 0, 0]);
        assert_eq!(scenario.correct_recognitions, 40_000);
    }

    #[test]
    fn game_visits_have_typed_valid_rounds_and_outcomes() {
        let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
        let results = scenario
            .sessions
            .iter()
            .filter_map(|session| {
                if let SimulatedActivity::Game(result) = &session.activity {
                    Some(result)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(results.len(), scenario.game_visits);
        assert!(!results.is_empty());
        assert!(results.iter().all(|result| result.is_valid()));
    }

    #[test]
    fn projection_rejects_invalid_game_result() {
        let mut scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
        let result = scenario
            .sessions
            .iter_mut()
            .find_map(|session| {
                if let SimulatedActivity::Game(crate::games::GameResult::IconPairs(result)) =
                    &mut session.activity
                {
                    Some(result)
                } else {
                    None
                }
            })
            .unwrap();
        result.summary.elapsed_seconds = Some(0);
        assert_eq!(
            verify(&scenario),
            Err(ScenarioBuildError::InvalidGameResult)
        );
    }

    #[test]
    fn generated_game_ids_are_registered() {
        for game in super::super::catalog::GAMES {
            assert!(super::super::catalog::Game::from_slug(game.slug()).is_some());
        }
    }

    #[test]
    fn advance_reports_progress_and_respects_cancellation() {
        let mut builder = ScenarioBuilder::new(ScenarioConfiguration::default(), end()).unwrap();
        let cancellation = CancellationToken::default();
        let first = builder
            .advance(
                &cancellation,
                AdvanceOptions {
                    operation_budget: 3,
                },
            )
            .unwrap();
        assert_eq!(first.processed, 3);
        assert!(!first.finished);
        assert_eq!(first.completed_work, 3);
        assert!(first.total_work > first.completed_work);
        assert_eq!(first.percentage(35), 0);

        cancellation.cancel();
        assert_eq!(
            builder.advance(&cancellation, AdvanceOptions::default()),
            Err(ScenarioBuildError::Cancelled),
        );
    }

    #[test]
    fn configuration_reports_structured_error() {
        let configuration = ScenarioConfiguration {
            months: 2,
            ..ScenarioConfiguration::default()
        };
        assert_eq!(
            configuration.validate(),
            Err(ScenarioConfigError::InvalidMonths { months: 2 }),
        );
    }

    #[test]
    fn invalid_configurations_fail_without_partial_output() {
        let mut configuration = ScenarioConfiguration::default();
        configuration.stage_weights = [20; 7];
        assert!(generate(configuration, end()).is_err());
        configuration = ScenarioConfiguration::default();
        configuration.radical_items = 215;
        assert!(generate(configuration, end()).is_err());
    }
    #[test]
    fn nonqualifying_observations_match_their_subject_policy() {
        let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
        let mut grammar = 0;
        let mut radicals = 0;
        for session in &scenario.sessions {
            if let SimulatedActivity::Practice(attempts) = &session.activity {
                for attempt in attempts {
                    if attempt.qualifying_recognition {
                        continue;
                    }
                    let exercise =
                        super::super::catalog::Exercise::from_slug(attempt.exercise_id).unwrap();
                    match attempt.subject {
                        LearningSubject::Grammar => {
                            assert!(GrammarPolicy::supports(exercise));
                            grammar += 1;
                        }
                        LearningSubject::Radical => {
                            assert!(RadicalPolicy::supports(exercise));
                            radicals += 1;
                        }
                        LearningSubject::Vocabulary => {
                            assert!(VocabularyPolicy::supports(exercise));
                        }
                        LearningSubject::Hanzi => {}
                    }
                }
            }
        }
        assert!(grammar > 0);
        assert!(radicals > 0);
    }

    #[test]
    fn disabling_all_grammar_activities_rejects_grammar_target() {
        use super::super::catalog::{EXERCISES, Exercise};

        let mut configuration = ScenarioConfiguration::default();
        for (exercise, weight) in EXERCISES
            .iter()
            .zip(configuration.activity_distribution.exercises.iter_mut())
        {
            if GrammarPolicy::supports(*exercise) {
                *weight = 0;
            }
        }
        assert!(
            configuration
                .activity_distribution
                .exercises
                .iter()
                .any(|weight| *weight > 0)
        );
        assert_eq!(
            configuration.validate(),
            Err(ScenarioConfigError::NoExercisesForSubject { subject: "grammar" }),
        );
        assert!(EXERCISES.contains(&Exercise::Matching));
    }
}
