use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{LexicalEntry, LexicalEntryId, ModelProvenance, ReviewStatus, SenseId};

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualFamilyDraft {
    pub label: String,
    pub definition: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualDraft {
    pub representation_kind: RepresentationKind,
    pub interpretation: VisualInterpretation,
    pub visual_subject: String,
    pub existing_family_ids: Vec<String>,
    pub proposed_families: Vec<VisualFamilyDraft>,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualAssessmentDraft {
    pub outcome: VisualAssessmentOutcome,
    pub rationale: String,
    pub representations: Vec<VisualDraft>,
}

impl VisualAssessmentDraft {
    pub fn validate_shape(&self, methodology: &VisualMethodology) -> Result<(), VisualError> {
        if !canonical_text(&self.rationale, methodology.max_rationale_chars as usize)
            || self.representations.len() > methodology.max_representations as usize
            || !self.outcome.accepts_count(self.representations.len())
        {
            return Err(VisualError::Representation("invalid assessment draft"));
        }
        for representation in &self.representations {
            if !canonical_text(&representation.visual_subject, methodology.max_subject_chars as usize)
                || !canonical_text(&representation.rationale, methodology.max_rationale_chars as usize)
                || representation.existing_family_ids.len() + representation.proposed_families.len()
                    > methodology.max_family_memberships as usize
                || representation.existing_family_ids.iter().any(|id| !checksum(id))
                || (representation.interpretation == VisualInterpretation::Standalone
                    && representation.representation_kind == RepresentationKind::Metaphor)
            {
                return Err(VisualError::Representation("invalid depiction draft"));
            }
            for family in &representation.proposed_families {
                if !canonical_text(&family.label, MAX_FAMILY_LABEL_CHARS)
                    || !canonical_text(&family.definition, MAX_FAMILY_DEFINITION_CHARS)
                {
                    return Err(VisualError::Family(family.label.clone()));
                }
            }
        }
        Ok(())
    }

    pub fn canonicalize(&mut self) {
        self.rationale = normalized_text(&self.rationale);
        for draft in &mut self.representations {
            draft.visual_subject = normalized_text(&draft.visual_subject);
            draft.rationale = normalized_text(&draft.rationale);
            draft.existing_family_ids.sort_unstable();
            for family in &mut draft.proposed_families {
                family.label = normalized_text(&family.label);
                family.definition = normalized_text(&family.definition);
            }
            draft.proposed_families.sort_unstable_by(|left, right| left.label.cmp(&right.label));
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualProposal {
    pub entry_id: LexicalEntryId,
    pub sense_id: SenseId,
    pub input_sha256: String,
    pub proposal_sha256: String,
    pub model_provenance: ModelProvenance,
    pub draft: VisualAssessmentDraft,
}

struct PreparedProposal {
    families: Vec<VisualFamily>,
    representations: Vec<VisualRepresentation>,
    assessment: VisualAssessment,
}

impl VisualDataset {
    pub fn validate_proposal(
        &self,
        entry: &LexicalEntry,
        proposal: &VisualProposal,
        sha256: impl Fn(&[u8]) -> String,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<(), VisualError> {
        self.prepare_proposal(entry, proposal, |bytes| Ok::<_, VisualError>(sha256(bytes)), normalize_pronunciation).map(|_| ())
    }

    pub fn apply_proposal(
        &mut self,
        entry: &LexicalEntry,
        proposal: &VisualProposal,
        sha256: impl Fn(&[u8]) -> String,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<(), VisualError> {
        self.try_apply_proposal(entry, proposal, |bytes| Ok::<_, VisualError>(sha256(bytes)), normalize_pronunciation)
    }

    pub fn try_apply_proposal<E: From<VisualError>>(
        &mut self,
        entry: &LexicalEntry,
        proposal: &VisualProposal,
        sha256: impl Fn(&[u8]) -> Result<String, E>,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<(), E> {
        let prepared = self.prepare_proposal(entry, proposal, sha256, normalize_pronunciation)?;
        self.families.extend(prepared.families);
        self.representations.extend(prepared.representations);
        self.assessments.push(prepared.assessment);
        Ok(())
    }

    fn prepare_proposal<E: From<VisualError>>(
        &self,
        entry: &LexicalEntry,
        proposal: &VisualProposal,
        sha256: impl Fn(&[u8]) -> Result<String, E>,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<PreparedProposal, E> {
        self.methodology.validate()?;
        if sha256(&self.definition_bytes())? != self.methodology.definition_sha256 {
            return Err(VisualError::Methodology("definition fingerprint mismatch").into());
        }
        if proposal.entry_id != entry.id {
            return Err(VisualError::Target {
                entry_id: proposal.entry_id.get(),
                sense_id: proposal.sense_id.get(),
            }.into());
        }
        let input = VisualInput::from_entry(entry, proposal.sense_id, &self.methodology, normalize_pronunciation)?;
        if sha256(&input.fingerprint_bytes())? != proposal.input_sha256 {
            return Err(VisualError::Stale(proposal.sense_id.get()).into());
        }
        if self.assessments.iter().any(|assessment| assessment.sense_id == proposal.sense_id) {
            return Err(VisualError::Representation("assessment already exists").into());
        }
        let draft = &proposal.draft;
        draft.validate_shape(&self.methodology)?;
        let provenance = VisualProvenance::ai(proposal.model_provenance.clone(), proposal.proposal_sha256.clone());
        provenance.validate()?;

        let existing_families: BTreeMap<_, _> = self.families.iter()
            .map(|family| (family.family_id.as_str(), family)).collect();
        let mut known_names = BTreeMap::new();
        for family in &self.families {
            known_names.insert(normalized_label(&family.label), family.family_id.clone());
            for alias in &family.aliases {
                known_names.insert(normalized_label(alias), family.family_id.clone());
            }
        }
        let existing_representations: BTreeMap<_, _> = self.representations.iter()
            .map(|record| (record.representation_id.as_str(), record)).collect();
        let mut new_families: BTreeMap<String, VisualFamily> = BTreeMap::new();
        let mut new_representations: BTreeMap<String, VisualRepresentation> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut links = Vec::new();

        for (index, representation) in draft.representations.iter().enumerate() {
            let mut family_ids = BTreeSet::new();
            for id in &representation.existing_family_ids {
                if !existing_families.contains_key(id.as_str()) || !family_ids.insert(id.clone()) {
                    return Err(VisualError::Family(id.clone()).into());
                }
            }
            for family in &representation.proposed_families {
                let name = normalized_label(&family.label);
                let id = if let Some(id) = known_names.get(&name) {
                    let record = existing_families.get(id.as_str()).copied()
                        .or_else(|| new_families.get(id))
                        .ok_or_else(|| VisualError::Family(family.label.clone()))?;
                    if record.definition != family.definition {
                        return Err(VisualError::Family(format!("existing family '{}' has a different definition; reuse its identifier", record.label)).into());
                    }
                    id.clone()
                } else {
                    let id = sha256(&VisualFamily::identity_bytes(&family.label))?;
                    let record = VisualFamily {
                        family_id: id.clone(),
                        label: family.label.clone(),
                        definition: family.definition.clone(),
                        aliases: Vec::new(),
                        provenance: provenance.clone(),
                        review_status: ReviewStatus::Pending,
                    };
                    record.validate()?;
                    if existing_families.contains_key(id.as_str()) || new_families.contains_key(&id) {
                        return Err(VisualError::Family("family identity collision".into()).into());
                    }
                    known_names.insert(name, id.clone());
                    new_families.insert(id.clone(), record);
                    id
                };
                if !family_ids.insert(id.clone()) {
                    return Err(VisualError::Family(id).into());
                }
            }
            if representation.interpretation == VisualInterpretation::Standalone && family_ids.is_empty() {
                return Err(VisualError::Representation("standalone depiction requires a family").into());
            }
            let family_ids: Vec<_> = family_ids.into_iter().collect();
            let id = sha256(&VisualRepresentation::identity_bytes(
                representation.representation_kind,
                &representation.visual_subject,
            ))?;
            if !seen.insert(id.clone()) {
                return Err(VisualError::Representation("duplicate depiction in assessment").into());
            }
            if let Some(existing) = existing_representations.get(id.as_str()) {
                if existing.representation_kind != representation.representation_kind
                    || existing.visual_subject != representation.visual_subject
                    || existing.family_ids.iter().cloned().collect::<BTreeSet<_>>()
                        != family_ids.iter().cloned().collect::<BTreeSet<_>>()
                {
                    return Err(VisualError::Representation("shared depiction must retain existing family memberships").into());
                }
            } else {
                let record = VisualRepresentation {
                    representation_id: id.clone(),
                    representation_kind: representation.representation_kind,
                    visual_subject: representation.visual_subject.clone(),
                    family_ids,
                    provenance: provenance.clone(),
                    review_status: ReviewStatus::Pending,
                };
                let known_families = existing_families.keys().copied()
                    .chain(new_families.keys().map(String::as_str)).collect();
                record.validate(&known_families)?;
                new_representations.insert(id.clone(), record);
            }
            links.push(VisualAssessmentRepresentation {
                representation_id: id,
                interpretation: representation.interpretation,
                rationale: representation.rationale.clone(),
                rank: index as u32 + 1,
                review_status: ReviewStatus::Pending,
            });
        }
        let assessment = VisualAssessment {
            methodology_id: self.methodology.methodology_id.clone(),
            version: self.methodology.version,
            entry_id: proposal.entry_id,
            sense_id: proposal.sense_id,
            outcome: draft.outcome,
            rationale: draft.rationale.clone(),
            representations: links,
            provenance,
            input_sha256: proposal.input_sha256.clone(),
            review_status: ReviewStatus::Pending,
        };
        let known_representations = existing_representations.into_iter()
            .chain(new_representations.iter().map(|(id, record)| (id.as_str(), record)))
            .collect();
        assessment.validate(&self.methodology, &known_representations)?;
        Ok(PreparedProposal {
            families: new_families.into_values().collect(),
            representations: new_representations.into_values().collect(),
            assessment,
        })
    }
}
