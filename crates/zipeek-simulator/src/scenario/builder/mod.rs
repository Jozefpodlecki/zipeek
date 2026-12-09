mod advance;
mod finalize;

use std::collections::BTreeMap;
use chrono::{DateTime, Duration, Utc};

use crate::catalog::Game;
use crate::distribution::StageDistribution;
use crate::error::ScenarioBuildError;
use crate::random::{RandomDomain, SimulationRng};
use super::{LearningSubject, ScenarioConfiguration, SimulatedAttempt, SimulatedSession};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GenerationPhase {
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
    IncidentalVocabulary,
    Games,
    Finished,
}

impl GenerationPhase {
    const fn next(self) -> Self {
        match self {
            Self::Vocabulary => Self::Hanzi,
            Self::Hanzi => Self::Radical,
            Self::Radical => Self::Grammar,
            Self::Grammar => Self::IncidentalVocabulary,
            Self::IncidentalVocabulary => Self::Games,
            Self::Games | Self::Finished => Self::Finished,
        }
    }

    const fn rehearsal_subject(self) -> Option<LearningSubject> {
        match self {
            Self::Vocabulary => Some(LearningSubject::Vocabulary),
            Self::Hanzi => Some(LearningSubject::Hanzi),
            Self::Radical => Some(LearningSubject::Radical),
            Self::Grammar => Some(LearningSubject::Grammar),
            _ => None,
        }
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
    rehearsal_rng: SimulationRng,
    rehearsal_events: BTreeMap<(usize, usize), Vec<SimulatedAttempt>>,
    events: BTreeMap<(usize, usize), Vec<SimulatedAttempt>>,
    phase: GenerationPhase,
    index: usize,
    rotation: usize,
    sessions: Vec<SimulatedSession>,
    game_visits: usize,
    game_exposure: BTreeMap<Game, usize>,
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
            rehearsal_rng: SimulationRng::seeded(
                configuration.seed,
                RandomDomain::RepeatedPractice,
            ),
            rehearsal_events: BTreeMap::new(),
            events: BTreeMap::new(),
            phase: GenerationPhase::Vocabulary,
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
            GenerationPhase::Vocabulary => self.index,
            GenerationPhase::Hanzi => self.configuration.vocabulary_items + self.index,
            GenerationPhase::Radical => {
                self.configuration.vocabulary_items + self.configuration.hanzi_items + self.index
            }
            GenerationPhase::Grammar => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.index
            }
            GenerationPhase::IncidentalVocabulary => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.configuration.grammar_items
                    + self.index
            }
            GenerationPhase::Games => {
                self.configuration.vocabulary_items
                    + self.configuration.hanzi_items
                    + self.configuration.radical_items
                    + self.configuration.grammar_items
                    + self.days
                    + self.index
            }
            GenerationPhase::Finished => total,
        };
        (completed.min(total), total)
    }
}
