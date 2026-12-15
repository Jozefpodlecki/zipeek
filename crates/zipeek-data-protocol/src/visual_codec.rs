use crate::{CodecError, LexicalEntryId, ModelProvenance, SenseId, wire};
use crate::visual::*;

impl TryFrom<i32> for RepresentationKind {
    type Error = CodecError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Object),
            2 => Ok(Self::Action),
            3 => Ok(Self::Attribute),
            4 => Ok(Self::Scene),
            5 => Ok(Self::Metaphor),
            _ => Err(CodecError::EnumValue { kind: "RepresentationKind", value }),
        }
    }
}

impl TryFrom<i32> for VisualInterpretation {
    type Error = CodecError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Standalone),
            2 => Ok(Self::Contextual),
            _ => Err(CodecError::EnumValue { kind: "VisualInterpretation", value }),
        }
    }
}

impl TryFrom<i32> for VisualAssessmentOutcome {
    type Error = CodecError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Representable),
            2 => Ok(Self::NotRepresentable),
            _ => Err(CodecError::EnumValue { kind: "VisualAssessmentOutcome", value }),
        }
    }
}

impl TryFrom<i32> for VisualOrigin {
    type Error = CodecError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Editorial),
            2 => Ok(Self::AiAssisted),
            _ => Err(CodecError::EnumValue { kind: "VisualOrigin", value }),
        }
    }
}

impl From<VisualKindDefinition> for wire::VisualKindDefinition {
    fn from(value: VisualKindDefinition) -> Self {
        Self {
            kind: value.kind as i32,
            description: value.description,
        }
    }
}

impl TryFrom<wire::VisualKindDefinition> for VisualKindDefinition {
    type Error = CodecError;

    fn try_from(value: wire::VisualKindDefinition) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: value.kind.try_into()?,
            description: value.description,
        })
    }
}

impl From<VisualMethodology> for wire::VisualMethodology {
    fn from(value: VisualMethodology) -> Self {
        Self {
            methodology_id: value.methodology_id,
            version: value.version,
            description: value.description,
            classifications: value.classifications.into_iter().map(Into::into).collect(),
            max_subject_chars: value.max_subject_chars,
            max_rationale_chars: value.max_rationale_chars,
            fingerprint_contract: value.fingerprint_contract,
            definition_sha256: value.definition_sha256,
            max_family_memberships: value.max_family_memberships,
            max_representations: value.max_representations,
        }
    }
}

impl TryFrom<wire::VisualMethodology> for VisualMethodology {
    type Error = CodecError;

    fn try_from(value: wire::VisualMethodology) -> Result<Self, Self::Error> {
        Ok(Self {
            methodology_id: value.methodology_id,
            version: value.version,
            description: value.description,
            classifications: value.classifications
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            max_subject_chars: value.max_subject_chars,
            max_rationale_chars: value.max_rationale_chars,
            fingerprint_contract: value.fingerprint_contract,
            definition_sha256: value.definition_sha256,
            max_family_memberships: value.max_family_memberships,
            max_representations: value.max_representations,
        })
    }
}

impl From<VisualProvenance> for wire::VisualProvenance {
    fn from(value: VisualProvenance) -> Self {
        Self {
            origin: value.origin as i32,
            model_provenance: value.model_provenance.map(|model| wire::ModelProvenance { provider: model.provider, model: model.model }),
            proposal_sha256: value.proposal_sha256,
        }
    }
}

impl TryFrom<wire::VisualProvenance> for VisualProvenance {
    type Error = CodecError;

    fn try_from(value: wire::VisualProvenance) -> Result<Self, Self::Error> {
        Ok(Self {
            origin: value.origin.try_into()?,
            model_provenance: value.model_provenance.map(|model| ModelProvenance { provider: model.provider, model: model.model }),
            proposal_sha256: value.proposal_sha256,
        })
    }
}

impl From<VisualFamily> for wire::VisualFamily {
    fn from(value: VisualFamily) -> Self {
        Self {
            family_id: value.family_id,
            label: value.label,
            definition: value.definition,
            aliases: value.aliases,
            provenance: Some(value.provenance.into()),
            review_status: value.review_status as i32,
        }
    }
}

impl TryFrom<wire::VisualFamily> for VisualFamily {
    type Error = CodecError;

    fn try_from(value: wire::VisualFamily) -> Result<Self, Self::Error> {
        Ok(Self {
            family_id: value.family_id,
            label: value.label,
            definition: value.definition,
            aliases: value.aliases,
            provenance: value.provenance
                .ok_or(CodecError::MissingField("visual.family.provenance"))?
                .try_into()?,
            review_status: value.review_status.try_into()?,
        })
    }
}

impl From<VisualRepresentation> for wire::VisualRepresentation {
    fn from(value: VisualRepresentation) -> Self {
        Self {
            representation_id: value.representation_id,
            representation_kind: value.representation_kind as i32,
            visual_subject: value.visual_subject,
            family_ids: value.family_ids,
            provenance: Some(value.provenance.into()),
            review_status: value.review_status as i32,
        }
    }
}

impl TryFrom<wire::VisualRepresentation> for VisualRepresentation {
    type Error = CodecError;

    fn try_from(value: wire::VisualRepresentation) -> Result<Self, Self::Error> {
        Ok(Self {
            representation_id: value.representation_id,
            representation_kind: value.representation_kind.try_into()?,
            visual_subject: value.visual_subject,
            family_ids: value.family_ids,
            provenance: value.provenance
                .ok_or(CodecError::MissingField("visual.representation.provenance"))?
                .try_into()?,
            review_status: value.review_status.try_into()?,
        })
    }
}

impl From<VisualAssessmentRepresentation> for wire::VisualAssessmentRepresentation {
    fn from(value: VisualAssessmentRepresentation) -> Self {
        Self {
            representation_id: value.representation_id,
            interpretation: value.interpretation as i32,
            rationale: value.rationale,
            rank: value.rank,
            review_status: value.review_status as i32,
        }
    }
}

impl TryFrom<wire::VisualAssessmentRepresentation> for VisualAssessmentRepresentation {
    type Error = CodecError;

    fn try_from(value: wire::VisualAssessmentRepresentation) -> Result<Self, Self::Error> {
        Ok(Self {
            representation_id: value.representation_id,
            interpretation: value.interpretation.try_into()?,
            rationale: value.rationale,
            rank: value.rank,
            review_status: value.review_status.try_into()?,
        })
    }
}

impl From<VisualAssessment> for wire::VisualAssessment {
    fn from(value: VisualAssessment) -> Self {
        Self {
            methodology_id: value.methodology_id,
            version: value.version,
            entry_id: value.entry_id.get(),
            sense_id: value.sense_id.get(),
            outcome: value.outcome as i32,
            rationale: value.rationale,
            representations: value.representations.into_iter().map(Into::into).collect(),
            provenance: Some(value.provenance.into()),
            input_sha256: value.input_sha256,
            review_status: value.review_status as i32,
        }
    }
}

impl TryFrom<wire::VisualAssessment> for VisualAssessment {
    type Error = CodecError;

    fn try_from(value: wire::VisualAssessment) -> Result<Self, Self::Error> {
        Ok(Self {
            methodology_id: value.methodology_id,
            version: value.version,
            entry_id: LexicalEntryId::new(value.entry_id)?,
            sense_id: SenseId::new(value.sense_id)?,
            outcome: value.outcome.try_into()?,
            rationale: value.rationale,
            representations: value.representations
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            provenance: value.provenance
                .ok_or(CodecError::MissingField("visual.assessment.provenance"))?
                .try_into()?,
            input_sha256: value.input_sha256,
            review_status: value.review_status.try_into()?,
        })
    }
}

impl From<VisualDataset> for wire::VisualDataset {
    fn from(value: VisualDataset) -> Self {
        Self {
            methodology: Some(value.methodology.into()),
            families: value.families.into_iter().map(Into::into).collect(),
            representations: value.representations.into_iter().map(Into::into).collect(),
            assessments: value.assessments.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::VisualDataset> for VisualDataset {
    type Error = CodecError;

    fn try_from(value: wire::VisualDataset) -> Result<Self, Self::Error> {
        Ok(Self {
            methodology: value.methodology
                .ok_or(CodecError::MissingField("visual.methodology"))?
                .try_into()?,
            families: value.families
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            representations: value.representations
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            assessments: value.assessments
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}
