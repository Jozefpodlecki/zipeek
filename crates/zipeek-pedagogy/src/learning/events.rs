use super::study_sets;
use super::study_sets::CharacterStudySet;
use serde::{Deserialize, Serialize};
use std::slice;
use thiserror::Error;

use super::assessment::{AssessmentCapability, ExerciseOutcome};
use super::games::GameResult;
use super::recorded_games::RecordedGameDetails;
use crate::local_day_number;

pub const EVIDENCE_VERSION: u16 = 4;
pub const MAX_EVENT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ATTEMPTS: usize = 10_000;
pub const DAY_MS: i64 = 86_400_000;
pub const MAX_TIMESTAMP_MS: i64 = 253_402_300_799_999;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventId(pub String);

impl EventId {
    pub fn valid(&self) -> bool {
        !self.0.is_empty()
            && self.0.len() <= 160
            && self
                .0
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_:./".contains(&byte))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "domain", content = "identity", rename_all = "snake_case")]
pub enum LearningItem {
    Vocabulary(i32),
    Hanzi(char),
    Radical(u16),
    Grammar(String),
}

impl LearningItem {
    pub fn valid(&self) -> bool {
        match self {
            Self::Vocabulary(id) => *id > 0,
            Self::Hanzi(character) => {
                matches!(*character as u32, 0x3400..=0x9fff | 0x20000..=0x323af)
            }
            Self::Radical(number) => (1..=214).contains(number),
            Self::Grammar(id) => {
                !id.trim().is_empty() && id.len() <= 128 && !id.chars().any(char::is_control)
            }
        }
    }

    pub const fn domain(&self) -> &'static str {
        match self {
            Self::Vocabulary(_) => "vocabulary",
            Self::Hanzi(_) => "hanzi",
            Self::Radical(_) => "radical",
            Self::Grammar(_) => "grammar",
        }
    }

    pub fn key(&self) -> String {
        match self {
            Self::Vocabulary(id) => id.to_string(),
            Self::Hanzi(character) => character.to_string(),
            Self::Radical(number) => number.to_string(),
            Self::Grammar(id) => id.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearningTime {
    pub utc_ms: i64,
    pub timezone_iana: String,
    pub offset_minutes: i32,
    pub local_date: String,
}

impl LearningTime {
    pub fn validate(&self) -> Result<(), RecordingError> {
        if self.utc_ms <= 0
            || self.utc_ms > MAX_TIMESTAMP_MS
            || !(-840..=840).contains(&self.offset_minutes)
            || self.timezone_iana.trim().is_empty()
            || self.timezone_iana.len() > 100
        {
            return Err(RecordingError::InvalidTime);
        }
        let day = local_day_number(&self.local_date).map_err(|_| RecordingError::InvalidTime)?;
        let local = self
            .utc_ms
            .checked_add(i64::from(self.offset_minutes) * 60_000)
            .ok_or(RecordingError::InvalidTime)?;
        if local.div_euclid(DAY_MS) != day {
            return Err(RecordingError::InvalidTime);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordingSource {
    Learner,
    Simulator,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearningAttempt {
    pub id: EventId,
    pub exercise_id: String,
    pub occurred_at: LearningTime,
    pub outcome: ExerciseOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "result", rename_all = "snake_case")]
pub enum LearningEventKind {
    Practice { attempts: Vec<LearningAttempt> },
    Game(GameResult),
    StudySet(CharacterStudySet),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearningEvent {
    pub version: u16,
    pub id: EventId,
    pub practice_session_id: Option<EventId>,
    pub started_at_ms: Option<i64>,
    pub completed_at: LearningTime,
    pub source: RecordingSource,
    pub recognition_policy: crate::RecognitionPolicy,
    pub context: Option<String>,
    pub activity: LearningEventKind,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RecordingError {
    #[error("Invalid learning-event identity or version")]
    InvalidIdentity,
    #[error("Invalid learning-event time or recorded local day")]
    InvalidTime,
    #[error("Invalid learning attempt: {0}")]
    InvalidAttempt(String),
    #[error("Invalid game result")]
    InvalidGame,
    #[error("Invalid study-set acquisition")]
    InvalidStudySet,
    #[error("Cannot serialize learning evidence: {0}")]
    Serialization(String),
    #[error("Learning event exceeds the recording limit")]
    TooLarge,
    #[error("Conflicting existing event: {0}")]
    Conflict(String),
}

impl LearningEvent {
    pub fn logical_session_id(&self) -> &EventId {
        self.practice_session_id.as_ref().unwrap_or(&self.id)
    }

    pub fn validate(&self) -> Result<(), RecordingError> {
        if self.version != EVIDENCE_VERSION
            || !self.id.valid()
            || !self.recognition_policy.valid()
            || self
                .context
                .as_ref()
                .is_some_and(|value| value.len() > 160 || value.chars().any(char::is_control))
        {
            return Err(RecordingError::InvalidIdentity);
        }
        if let Some(session) = &self.practice_session_id {
            let ordinal = self.id.0.strip_prefix(&format!("{}/round/", session.0));
            let valid_ordinal = ordinal.is_some_and(|value| {
                value
                    .parse::<usize>()
                    .is_ok_and(|index| index < MAX_ATTEMPTS && index.to_string() == value)
            });
            if !session.valid()
                || !valid_ordinal
                || self.source != RecordingSource::Learner
                || !matches!(&self.activity, LearningEventKind::Practice { attempts } if attempts.len() == 1)
            {
                return Err(RecordingError::InvalidIdentity);
            }
        }
        self.completed_at.validate()?;
        if self
            .started_at_ms
            .is_some_and(|start| start <= 0 || start > self.completed_at.utc_ms)
        {
            return Err(RecordingError::InvalidTime);
        }
        match &self.activity {
            LearningEventKind::Practice { attempts } => {
                if attempts.is_empty() || attempts.len() > MAX_ATTEMPTS {
                    return Err(RecordingError::InvalidAttempt(
                        "Invalid attempt count".into(),
                    ));
                }
                let mut previous = self.started_at_ms.ok_or(RecordingError::InvalidTime)?;
                for (index, attempt) in attempts.iter().enumerate() {
                    attempt.occurred_at.validate()?;
                    if attempt.id.0 != format!("{}:{index}", self.id.0)
                        || attempt.exercise_id.is_empty()
                        || attempt.exercise_id.len() > 64
                        || !attempt
                            .exercise_id
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b == b'-')
                        || attempt.occurred_at.utc_ms < previous
                        || attempt.occurred_at.utc_ms > self.completed_at.utc_ms
                    {
                        return Err(RecordingError::InvalidAttempt(attempt.id.0.clone()));
                    }
                    previous = attempt.occurred_at.utc_ms;
                    match &attempt.outcome {
                        ExerciseOutcome::Assessed(value) if !value.valid() => {
                            return Err(RecordingError::InvalidAttempt(attempt.id.0.clone()));
                        }
                        ExerciseOutcome::Scored { earned, possible }
                            if *possible == 0 || earned > possible =>
                        {
                            return Err(RecordingError::InvalidAttempt(attempt.id.0.clone()));
                        }
                        _ => {}
                    }
                    if let ExerciseOutcome::Assessed(value) = &attempt.outcome {
                        for observation in &value.item_evidence {
                            if observation.recognition_validated
                                && (!matches!(
                                    attempt.exercise_id.as_str(),
                                    "matching" | "multiple-choice"
                                ) || !matches!(
                                    (&observation.item, observation.capability),
                                    (
                                        Some(LearningItem::Hanzi(_)),
                                        AssessmentCapability::HanziRecognition
                                    ) | (
                                        Some(LearningItem::Vocabulary(_)),
                                        AssessmentCapability::VocabularyMeaningMatching
                                    )
                                ))
                            {
                                return Err(RecordingError::InvalidAttempt(attempt.id.0.clone()));
                            }
                        }
                    }
                }
            }
            LearningEventKind::Game(result) => {
                let synthetic = matches!(result, GameResult::Recorded(recorded)
                    if matches!(&recorded.details, RecordedGameDetails::SimulatedIconPairsObservations { .. }));
                if !result.is_valid() || (synthetic && self.source != RecordingSource::Simulator) {
                    return Err(RecordingError::InvalidGame);
                }
            }
            LearningEventKind::StudySet(set) => study_sets::validate(slice::from_ref(set))
                .map_err(|_| RecordingError::InvalidStudySet)?,
            _ => {}
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<String, RecordingError> {
        self.validate()?;
        let json = serde_json::to_string(self)
            .map_err(|error| RecordingError::Serialization(error.to_string()))?;
        if json.len() > MAX_EVENT_BYTES {
            return Err(RecordingError::TooLarge);
        }
        Ok(json)
    }

    pub fn decode(json: &str) -> Result<Self, RecordingError> {
        if json.len() > MAX_EVENT_BYTES {
            return Err(RecordingError::TooLarge);
        }
        let event: Self = serde_json::from_str(json)
            .map_err(|error| RecordingError::Serialization(error.to_string()))?;
        event.validate()?;
        Ok(event)
    }
}

pub fn capability_key(capability: AssessmentCapability) -> &'static str {
    match capability {
        AssessmentCapability::HandwritingStrokeCompletion => "handwriting_stroke_completion",
        AssessmentCapability::CharacterSequenceConstruction => "character_sequence_construction",
        AssessmentCapability::LexicalCombination => "lexical_combination",
        AssessmentCapability::PinyinReading => "pinyin_reading",
        AssessmentCapability::HanziTyping => "hanzi_typing",
        AssessmentCapability::HanziRecognition => "hanzi_recognition",
        AssessmentCapability::EnglishGlossRecall => "english_gloss_recall",
        AssessmentCapability::ChineseMeaningRecall => "chinese_meaning_recall",
        AssessmentCapability::VocabularyMeaningMatching => "vocabulary_meaning_matching",
        AssessmentCapability::RadicalRecognition => "radical_recognition",
        AssessmentCapability::GrammarApplication => "grammar_application",
    }
}
