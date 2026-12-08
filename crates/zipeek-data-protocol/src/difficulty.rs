//! Versioned, provider-independent difficulty methodology and scoring.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{GrammarPatternId, LexicalEntryId, ModelProvenance, ReviewStatus, SenseId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DifficultyEntity {
    Hanzi,
    Vocabulary,
    Grammar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyFramework {
    pub id: String,
    pub version: u32,
    pub reference_population: String,
    pub status: String,
    pub minimum: u8,
    pub maximum: u8,
    pub minimum_weight_coverage: u8,
    pub aggregation: String,
    pub rounding: String,
    pub missing_policy: String,
    pub weight_unit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyLevel {
    pub score: u8,
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyRubric {
    pub score: u8,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssessmentMethod {
    Deterministic,
    EditorialOrAi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyMetric {
    pub id: String,
    pub weight: u8,
    pub assessment_method: AssessmentMethod,
    pub description: String,
    pub rubric: Vec<DifficultyRubric>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyMetrics {
    pub entity_type: DifficultyEntity,
    pub metrics: Vec<DifficultyMetric>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyCalibration {
    pub status: String,
    pub examples: Vec<DifficultyExample>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyExample {
    pub entity_type: DifficultyEntity,
    pub display: String,
    pub meaning: String,
    pub scores: BTreeMap<String, Option<u8>>,
    pub rationale: String,
}

/// An identity in the canonical linguistic catalogues, not a learner identity.
/// Hanzi use the exact Unicode character (simplified and traditional forms are
/// distinct); grammar pattern zero is a valid catalogue identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "entity_type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DifficultyTarget {
    Hanzi {
        character: char,
    },
    Vocabulary {
        entry_id: LexicalEntryId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sense_id: Option<SenseId>,
    },
    Grammar {
        pattern_id: GrammarPatternId,
    },
}

impl DifficultyTarget {
    pub const fn entity(&self) -> DifficultyEntity {
        match self {
            Self::Hanzi { .. } => DifficultyEntity::Hanzi,
            Self::Vocabulary { .. } => DifficultyEntity::Vocabulary,
            Self::Grammar { .. } => DifficultyEntity::Grammar,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DifficultyAssessmentOrigin {
    Deterministic,
    Editorial,
    AiAssisted,
}

/// Only the component assessments are authored. Derived aggregate scores are
/// calculated from the accompanying versioned methodology, never model output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyAssessment {
    pub target: DifficultyTarget,
    pub framework_id: String,
    pub version: u32,
    pub scores: BTreeMap<String, Option<u8>>,
    pub rationale: BTreeMap<String, String>,
    pub origin: DifficultyAssessmentOrigin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_provenance: Option<ModelProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_sha256: Option<String>,
    pub editorial_note: String,
    pub review_status: ReviewStatus,
}

/// The compiled representation of the six authoritative methodology files and
/// optional identity-linked assessment JSONL sidecar. No learner data belongs here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyDataset {
    pub framework: DifficultyFramework,
    pub levels: Vec<DifficultyLevel>,
    pub definitions: Vec<DifficultyMetrics>,
    pub calibration: DifficultyCalibration,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assessments: Vec<DifficultyAssessment>,
}

impl DifficultyDataset {
    pub fn definition(
        &self,
        entity: DifficultyEntity,
    ) -> Result<&DifficultyMetrics, DifficultyError> {
        self.definitions
            .iter()
            .find(|definition| definition.entity_type == entity)
            .ok_or(DifficultyError::Entity)
    }

    pub fn assessment_score(
        &self,
        assessment: &DifficultyAssessment,
    ) -> Result<DifficultyScore, DifficultyError> {
        if assessment.framework_id != self.framework.id
            || assessment.version != self.framework.version
        {
            return Err(DifficultyError::Framework);
        }
        let definition = self.definition(assessment.target.entity())?;
        if assessment.scores.len() != definition.metrics.len() {
            return Err(DifficultyError::Assessment(
                "every metric requires an explicit score or null",
            ));
        }
        let score = definition.score(&assessment.scores)?;
        for (id, value) in &assessment.scores {
            if value.is_some()
                && assessment
                    .rationale
                    .get(id)
                    .is_none_or(|note| !nonempty(note))
            {
                return Err(DifficultyError::Assessment("missing metric rationale"));
            }
        }
        if assessment
            .rationale
            .iter()
            .any(|(id, note)| !assessment.scores.contains_key(id) || !nonempty(note))
            || !nonempty(&assessment.editorial_note)
        {
            return Err(DifficultyError::Assessment(
                "invalid rationale or editorial note",
            ));
        }
        if let Some(provenance) = &assessment.model_provenance {
            if assessment.origin != DifficultyAssessmentOrigin::AiAssisted
                || !nonempty(&provenance.provider)
                || !nonempty(&provenance.model)
            {
                return Err(DifficultyError::Assessment("invalid model provenance"));
            }
        }
        if assessment.proposal_sha256.as_ref().is_some_and(|digest| {
            digest.len() != 64
                || !digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        }) {
            return Err(DifficultyError::Assessment("invalid proposal digest"));
        }
        Ok(score)
    }

    pub fn validate(&self) -> Result<(), DifficultyError> {
        validate_difficulty_methodology(
            &self.framework,
            &self.levels,
            &self.definitions,
            &self.calibration,
        )?;
        let mut targets = BTreeSet::new();
        for assessment in &self.assessments {
            if !targets.insert(&assessment.target) {
                return Err(DifficultyError::Assessment("duplicate difficulty target"));
            }
            self.assessment_score(assessment)?;
        }
        Ok(())
    }

    pub(crate) fn canonicalize(&mut self) {
        self.definitions
            .sort_unstable_by_key(|definition| definition.entity_type);
        self.assessments
            .sort_unstable_by(|left, right| left.target.cmp(&right.target));
    }

    pub(crate) fn is_canonical_order(&self) -> bool {
        self.definitions
            .is_sorted_by_key(|definition| definition.entity_type)
            && self
                .assessments
                .is_sorted_by(|left, right| left.target <= right.target)
    }
}

/// Integer hundredths of a 1–10 score; absent if any weighted metric is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DifficultyScore {
    pub assessed_weight: u8,
    pub hundredths: Option<u16>,
    pub level: Option<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DifficultyError {
    #[error("unsupported difficulty methodology")]
    Framework,
    #[error("difficulty levels or rubric must define exactly scores 1 through 10")]
    Scale,
    #[error("invalid or duplicate difficulty metric: {0}")]
    Metric(String),
    #[error("difficulty weights must sum to 100")]
    Weights,
    #[error("unknown or out-of-range metric value: {0}")]
    Value(String),
    #[error("duplicate or missing difficulty entity type")]
    Entity,
    #[error("empty or invalid calibration metadata")]
    Calibration,
    #[error("invalid difficulty assessment: {0}")]
    Assessment(&'static str),
    #[error("invalid objective difficulty input: {0}")]
    ObjectiveInput(&'static str),
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

impl DifficultyFramework {
    pub fn validate(&self, levels: &[DifficultyLevel]) -> Result<(), DifficultyError> {
        if self.id != "zipeek-difficulty"
            || self.version != 1
            || self.status != "provisional"
            || !nonempty(&self.reference_population)
            || self.minimum != 1
            || self.maximum != 10
            || self.minimum_weight_coverage != 100
            || self.aggregation != "weighted_mean"
            || self.rounding != "nearest_integer_half_up"
            || self.weight_unit != "integer_percent"
            || self.missing_policy != "null; no overall score until all weighted metrics are known"
        {
            return Err(DifficultyError::Framework);
        }
        if levels.len() != 10
            || levels.iter().enumerate().any(|(index, level)| {
                usize::from(level.score) != index + 1
                    || !nonempty(&level.label)
                    || !nonempty(&level.description)
            })
        {
            return Err(DifficultyError::Scale);
        }
        Ok(())
    }
}

impl DifficultyMetrics {
    pub fn validate(&self) -> Result<(), DifficultyError> {
        let mut names = BTreeSet::new();
        let mut weight = 0_u32;
        for metric in &self.metrics {
            if !nonempty(&metric.id)
                || !metric
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'_')
                || !names.insert(&metric.id)
                || metric.weight == 0
                || !nonempty(&metric.description)
            {
                return Err(DifficultyError::Metric(metric.id.clone()));
            }
            if metric.rubric.len() != 10
                || metric.rubric.iter().enumerate().any(|(index, rubric)| {
                    usize::from(rubric.score) != index + 1 || !nonempty(&rubric.description)
                })
            {
                return Err(DifficultyError::Scale);
            }
            weight += u32::from(metric.weight);
        }
        if weight != 100 {
            return Err(DifficultyError::Weights);
        }
        Ok(())
    }

    pub fn score(
        &self,
        values: &BTreeMap<String, Option<u8>>,
    ) -> Result<DifficultyScore, DifficultyError> {
        self.validate()?;
        for (id, value) in values {
            if !self.metrics.iter().any(|metric| &metric.id == id)
                || value.is_some_and(|score| !(1..=10).contains(&score))
            {
                return Err(DifficultyError::Value(id.clone()));
            }
        }
        let mut assessed_weight = 0_u8;
        let mut weighted = 0_u16;
        for metric in &self.metrics {
            if let Some(Some(value)) = values.get(&metric.id) {
                assessed_weight += metric.weight;
                weighted += u16::from(metric.weight) * u16::from(*value);
            }
        }
        Ok(DifficultyScore {
            assessed_weight,
            hundredths: (assessed_weight == 100).then_some(weighted),
            level: (assessed_weight == 100).then_some(((weighted + 50) / 100) as u8),
        })
    }
}

/// V1 frequency rank band. The caller must supply a verified rank and the
/// population size from the same pinned corpus and eligible catalogue.
/// Rank 1 is most frequent; ties must use their best shared rank.
pub fn frequency_difficulty(
    rank: Option<u32>,
    population: u32,
) -> Result<Option<u8>, DifficultyError> {
    let Some(rank) = rank else {
        return Ok(None);
    };
    if rank == 0 || population == 0 || rank > population {
        return Err(DifficultyError::ObjectiveInput(
            "frequency rank or population",
        ));
    }
    let band = 10 * (u64::from(rank) - 1) / u64::from(population) + 1;
    Ok(Some(band as u8))
}

/// V1 Hanzi stroke-count band; use the exact canonical written form.
pub fn stroke_difficulty(strokes: Option<u16>) -> Result<Option<u8>, DifficultyError> {
    let Some(strokes) = strokes else {
        return Ok(None);
    };
    let band = match strokes {
        0 => return Err(DifficultyError::ObjectiveInput("zero strokes")),
        1..=3 => 1,
        4..=5 => 2,
        6..=7 => 3,
        8..=9 => 4,
        10..=11 => 5,
        12..=13 => 6,
        14..=15 => 7,
        16..=18 => 8,
        19..=22 => 9,
        _ => 10,
    };
    Ok(Some(band))
}

pub fn validate_difficulty_methodology(
    framework: &DifficultyFramework,
    levels: &[DifficultyLevel],
    definitions: &[DifficultyMetrics],
    calibration: &DifficultyCalibration,
) -> Result<(), DifficultyError> {
    framework.validate(levels)?;
    let mut entities = BTreeMap::new();
    for definition in definitions {
        definition.validate()?;
        if entities
            .insert(definition.entity_type, definition)
            .is_some()
        {
            return Err(DifficultyError::Entity);
        }
    }
    if entities.len() != 3 {
        return Err(DifficultyError::Entity);
    }
    if calibration.status != "illustrative_not_validated" || calibration.examples.is_empty() {
        return Err(DifficultyError::Calibration);
    }
    let mut covered = BTreeSet::new();
    for example in &calibration.examples {
        let definition = entities
            .get(&example.entity_type)
            .ok_or(DifficultyError::Entity)?;
        if !nonempty(&example.display)
            || !nonempty(&example.meaning)
            || !nonempty(&example.rationale)
            || example.scores.len() != definition.metrics.len()
        {
            return Err(DifficultyError::Calibration);
        }
        definition.score(&example.scores)?;
        covered.insert(example.entity_type);
    }
    if covered.len() != entities.len() {
        return Err(DifficultyError::Calibration);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objective_bands_preserve_missing_and_reject_invalid_input() {
        assert_eq!(frequency_difficulty(None, 0).unwrap(), None);
        assert_eq!(frequency_difficulty(Some(1), 100).unwrap(), Some(1));
        assert_eq!(frequency_difficulty(Some(10), 100).unwrap(), Some(1));
        assert_eq!(frequency_difficulty(Some(11), 100).unwrap(), Some(2));
        assert_eq!(frequency_difficulty(Some(100), 100).unwrap(), Some(10));
        assert_eq!(frequency_difficulty(Some(1), 1).unwrap(), Some(1));
        assert!(frequency_difficulty(Some(0), 100).is_err());
        assert!(frequency_difficulty(Some(1), 0).is_err());
        assert!(frequency_difficulty(Some(101), 100).is_err());
        assert_eq!(stroke_difficulty(None).unwrap(), None);
        assert!(stroke_difficulty(Some(0)).is_err());
        for (strokes, expected) in [
            (1, 1),
            (3, 1),
            (4, 2),
            (5, 2),
            (6, 3),
            (7, 3),
            (8, 4),
            (9, 4),
            (10, 5),
            (11, 5),
            (12, 6),
            (13, 6),
            (14, 7),
            (15, 7),
            (16, 8),
            (18, 8),
            (19, 9),
            (22, 9),
            (23, 10),
        ] {
            assert_eq!(stroke_difficulty(Some(strokes)).unwrap(), Some(expected));
        }
    }
}
