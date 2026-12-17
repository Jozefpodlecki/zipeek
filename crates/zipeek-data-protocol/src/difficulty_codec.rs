use zipeek_core::material::Revision;
use std::collections::BTreeMap;
use wire::difficulty_target::Entity;

use crate::{
    CodecError, GrammarPatternId, LexicalEntryId, ModelProvenance, SenseId, difficulty as model,
    wire,
};

fn small(value: u32) -> Result<u8, CodecError> {
    u8::try_from(value).map_err(|_| CodecError::Difficulty("integer exceeds metric range"))
}

macro_rules! difficulty_enum {
    ($name:ident, $($variant:ident = $number:literal),+ $(,)?) => {
        impl From<model::$name> for i32 {
            fn from(value: model::$name) -> Self {
                match value { $(model::$name::$variant => $number,)+ }
            }
        }
        impl TryFrom<i32> for model::$name {
            type Error = CodecError;
            fn try_from(value: i32) -> Result<Self, Self::Error> {
                match value { $($number => Ok(Self::$variant),)+ _ => Err(CodecError::EnumValue { kind: stringify!($name), value }) }
            }
        }
    };
}

difficulty_enum!(DifficultyEntity, Hanzi = 1, Vocabulary = 2, Grammar = 3, Sentence = 4);
difficulty_enum!(AssessmentMethod, Deterministic = 1, EditorialOrAi = 2);
difficulty_enum!(
    DifficultyAssessmentOrigin,
    Deterministic = 1,
    Editorial = 2,
    AiAssisted = 3
);

fn encode_values(
    scores: BTreeMap<String, Option<u8>>,
    mut rationale: BTreeMap<String, String>,
) -> Vec<wire::DifficultyValue> {
    scores
        .into_iter()
        .map(|(metric_id, score)| {
            let rationale = rationale.remove(&metric_id);
            wire::DifficultyValue {
                metric_id,
                score: score.map(u32::from),
                rationale,
            }
        })
        .collect()
}

struct Values {
    scores: BTreeMap<String, Option<u8>>,
    rationale: BTreeMap<String, String>,
}

fn decode_values(values: Vec<wire::DifficultyValue>) -> Result<Values, CodecError> {
    if !values.is_sorted_by(|left, right| left.metric_id < right.metric_id) {
        return Err(CodecError::Noncanonical);
    }
    let mut scores = BTreeMap::new();
    let mut rationale = BTreeMap::new();
    for value in values {
        if let Some(note) = value.rationale {
            rationale.insert(value.metric_id.clone(), note);
        }
        scores.insert(value.metric_id, value.score.map(small).transpose()?);
    }
    Ok(Values { scores, rationale })
}

impl From<model::DifficultyFramework> for wire::DifficultyFramework {
    fn from(value: model::DifficultyFramework) -> Self {
        Self {
            id: value.id,
            version: value.version,
            reference_population: value.reference_population,
            status: value.status,
            minimum: u32::from(value.minimum),
            maximum: u32::from(value.maximum),
            minimum_weight_coverage: u32::from(value.minimum_weight_coverage),
            aggregation: value.aggregation,
            rounding: value.rounding,
            missing_policy: value.missing_policy,
            weight_unit: value.weight_unit,
        }
    }
}

impl TryFrom<wire::DifficultyFramework> for model::DifficultyFramework {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyFramework) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            version: value.version,
            reference_population: value.reference_population,
            status: value.status,
            minimum: small(value.minimum)?,
            maximum: small(value.maximum)?,
            minimum_weight_coverage: small(value.minimum_weight_coverage)?,
            aggregation: value.aggregation,
            rounding: value.rounding,
            missing_policy: value.missing_policy,
            weight_unit: value.weight_unit,
        })
    }
}

impl From<model::DifficultyLevel> for wire::DifficultyLevel {
    fn from(value: model::DifficultyLevel) -> Self {
        Self {
            score: u32::from(value.score),
            label: value.label,
            description: value.description,
        }
    }
}

impl TryFrom<wire::DifficultyLevel> for model::DifficultyLevel {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyLevel) -> Result<Self, Self::Error> {
        Ok(Self {
            score: small(value.score)?,
            label: value.label,
            description: value.description,
        })
    }
}

impl From<model::DifficultyRubric> for wire::DifficultyRubric {
    fn from(value: model::DifficultyRubric) -> Self {
        Self {
            score: u32::from(value.score),
            description: value.description,
        }
    }
}

impl TryFrom<wire::DifficultyRubric> for model::DifficultyRubric {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyRubric) -> Result<Self, Self::Error> {
        Ok(Self {
            score: small(value.score)?,
            description: value.description,
        })
    }
}

impl From<model::DifficultyMetric> for wire::DifficultyMetric {
    fn from(value: model::DifficultyMetric) -> Self {
        Self {
            id: value.id,
            weight: u32::from(value.weight),
            assessment_method: value.assessment_method.into(),
            description: value.description,
            rubric: value.rubric.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::DifficultyMetric> for model::DifficultyMetric {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyMetric) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            weight: small(value.weight)?,
            assessment_method: value.assessment_method.try_into()?,
            description: value.description,
            rubric: value
                .rubric
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<model::DifficultyMetrics> for wire::DifficultyMetrics {
    fn from(value: model::DifficultyMetrics) -> Self {
        Self {
            entity_type: value.entity_type.into(),
            metrics: value.metrics.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::DifficultyMetrics> for model::DifficultyMetrics {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyMetrics) -> Result<Self, Self::Error> {
        Ok(Self {
            entity_type: value.entity_type.try_into()?,
            metrics: value
                .metrics
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<model::DifficultyCalibration> for wire::DifficultyCalibration {
    fn from(value: model::DifficultyCalibration) -> Self {
        Self {
            status: value.status,
            examples: value.examples.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::DifficultyCalibration> for model::DifficultyCalibration {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyCalibration) -> Result<Self, Self::Error> {
        Ok(Self {
            status: value.status,
            examples: value
                .examples
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<model::DifficultyDataset> for wire::DifficultyDataset {
    fn from(value: model::DifficultyDataset) -> Self {
        Self {
            framework: Some(value.framework.into()),
            levels: value.levels.into_iter().map(Into::into).collect(),
            definitions: value.definitions.into_iter().map(Into::into).collect(),
            calibration: Some(value.calibration.into()),
            assessments: value.assessments.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::DifficultyDataset> for model::DifficultyDataset {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyDataset) -> Result<Self, Self::Error> {
        Ok(Self {
            framework: value
                .framework
                .ok_or(CodecError::MissingField("difficulty.framework"))?
                .try_into()?,
            levels: value
                .levels
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            definitions: value
                .definitions
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            calibration: value
                .calibration
                .ok_or(CodecError::MissingField("difficulty.calibration"))?
                .try_into()?,
            assessments: value
                .assessments
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<model::DifficultyExample> for wire::DifficultyExample {
    fn from(value: model::DifficultyExample) -> Self {
        Self {
            entity_type: value.entity_type.into(),
            display: value.display,
            meaning: value.meaning,
            values: encode_values(value.scores, BTreeMap::new()),
            rationale: value.rationale,
        }
    }
}

impl TryFrom<wire::DifficultyExample> for model::DifficultyExample {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyExample) -> Result<Self, Self::Error> {
        let metrics = decode_values(value.values)?;
        if !metrics.rationale.is_empty() {
            return Err(CodecError::Difficulty(
                "unexpected calibration metric rationale",
            ));
        }
        Ok(Self {
            entity_type: value.entity_type.try_into()?,
            display: value.display,
            meaning: value.meaning,
            scores: metrics.scores,
            rationale: value.rationale,
        })
    }
}

impl From<model::DifficultyTarget> for wire::DifficultyTarget {
    fn from(value: model::DifficultyTarget) -> Self {
        let entity = match value {
            model::DifficultyTarget::Hanzi { character } => Entity::Hanzi(character.to_string()),
            model::DifficultyTarget::Vocabulary { entry_id, sense_id } => {
                Entity::Vocabulary(wire::VocabularyDifficultyTarget {
                    entry_id: entry_id.get(),
                    sense_id: sense_id.map(SenseId::get),
                })
            }
            model::DifficultyTarget::Grammar { pattern_id } => {
                Entity::GrammarPatternId(pattern_id.get())
            }
            model::DifficultyTarget::Sentence { sentence_id, sentence_revision } => Entity::Sentence(wire::SentenceDifficultyTarget { sentence_id: sentence_id.to_string(), sentence_revision: sentence_revision.get().to_string() }),
        };
        Self {
            entity: Some(entity),
        }
    }
}

impl TryFrom<wire::DifficultyTarget> for model::DifficultyTarget {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyTarget) -> Result<Self, Self::Error> {
        match value
            .entity
            .ok_or(CodecError::MissingField("difficulty.target.entity"))?
        {
            Entity::Hanzi(text) => {
                let mut characters = text.chars();
                let character = characters
                    .next()
                    .ok_or(CodecError::Difficulty("empty Hanzi target"))?;
                if characters.next().is_some() {
                    return Err(CodecError::Difficulty("Hanzi target must be one character"));
                }
                Ok(Self::Hanzi { character })
            }
            Entity::Vocabulary(target) => Ok(Self::Vocabulary {
                entry_id: LexicalEntryId::new(target.entry_id)?,
                sense_id: target.sense_id.map(SenseId::new).transpose()?,
            }),
            Entity::Sentence(target) => {
                let sentence_id = target.sentence_id.parse().map_err(|_| CodecError::Difficulty("invalid sentence identity"))?;
                let revision = target.sentence_revision.parse::<u64>().ok().filter(|value| value.to_string() == target.sentence_revision).and_then(Revision::new).ok_or(CodecError::Difficulty("invalid sentence revision"))?;
                Ok(Self::Sentence { sentence_id, sentence_revision: revision })
            }
            Entity::GrammarPatternId(pattern_id) => Ok(Self::Grammar {
                pattern_id: GrammarPatternId::new(pattern_id),
            }),
        }
    }
}

impl From<model::DifficultyAssessment> for wire::DifficultyAssessment {
    fn from(value: model::DifficultyAssessment) -> Self {
        Self {
            target: Some(value.target.into()),
            framework_id: value.framework_id,
            version: value.version,
            values: encode_values(value.scores, value.rationale),
            origin: value.origin.into(),
            model_provenance: value.model_provenance.map(|model| wire::ModelProvenance {
                provider: model.provider,
                model: model.model,
            }),
            proposal_sha256: value.proposal_sha256,
            input_sha256: value.input_sha256,
            editorial_note: value.editorial_note,
            review_status: value.review_status.into(),
        }
    }
}

impl TryFrom<wire::DifficultyAssessment> for model::DifficultyAssessment {
    type Error = CodecError;
    fn try_from(value: wire::DifficultyAssessment) -> Result<Self, Self::Error> {
        let metrics = decode_values(value.values)?;
        Ok(Self {
            target: value
                .target
                .ok_or(CodecError::MissingField("difficulty.target"))?
                .try_into()?,
            framework_id: value.framework_id,
            version: value.version,
            scores: metrics.scores,
            rationale: metrics.rationale,
            origin: value.origin.try_into()?,
            model_provenance: value.model_provenance.map(|model| ModelProvenance {
                provider: model.provider,
                model: model.model,
            }),
            proposal_sha256: value.proposal_sha256,
            input_sha256: value.input_sha256,
            editorial_note: value.editorial_note,
            review_status: value.review_status.try_into()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReviewStatus;
    use prost::Message;

    #[test]
    fn assessment_input_fingerprint_round_trips() {
        let assessment = model::DifficultyAssessment {
            target: model::DifficultyTarget::Vocabulary {
                entry_id: LexicalEntryId::new(1).unwrap(),
                sense_id: Some(SenseId::new(2).unwrap()),
            },
            framework_id: "zipeek-difficulty".into(),
            version: 1,
            scores: BTreeMap::from([("visual".into(), Some(2)), ("frequency".into(), None)]),
            rationale: BTreeMap::from([("visual".into(), "Concrete object".into())]),
            origin: model::DifficultyAssessmentOrigin::AiAssisted,
            model_provenance: None,
            proposal_sha256: None,
            input_sha256: Some("a".repeat(64)),
            editorial_note: String::new(),
            review_status: ReviewStatus::Pending,
        };
        let wire = wire::DifficultyAssessment::from(assessment.clone());
        let decoded = wire::DifficultyAssessment::decode(wire.encode_to_vec().as_slice()).unwrap();
        assert_eq!(model::DifficultyAssessment::try_from(decoded).unwrap(), assessment);
    }
    #[test]
    fn personal_sentence_target_round_trips_exact_decimal_identity_and_revision() {
        let target = model::DifficultyTarget::Sentence { sentence_id: "9007199254740993".parse().unwrap(), sentence_revision: Revision::new(9).unwrap() };
        let wire = wire::DifficultyTarget::from(target.clone());
        let decoded = wire::DifficultyTarget::decode(wire.encode_to_vec().as_slice()).unwrap();
        assert_eq!(model::DifficultyTarget::try_from(decoded).unwrap(), target);
    }

}
