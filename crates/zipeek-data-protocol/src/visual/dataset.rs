use std::collections::{BTreeMap, BTreeSet};

use prost::Message;

use crate::{LexicalEntry, ReviewStatus, SenseId, wire};

use super::*;

impl VisualMethodology {
    pub fn validate(&self) -> Result<(), VisualError> {
        if self.methodology_id != VISUAL_METHODOLOGY_ID
            || self.version != VISUAL_METHODOLOGY_VERSION
            || !checksum(&self.definition_sha256)
            || !canonical_text(&self.description, 2000)
            || self.fingerprint_contract != VISUAL_INPUT_CONTRACT
            || self.max_subject_chars as usize != MAX_VISUAL_SUBJECT_CHARS
            || self.max_rationale_chars as usize != MAX_VISUAL_RATIONALE_CHARS
            || self.max_family_memberships as usize != MAX_VISUAL_FAMILIES
            || self.max_representations == 0
            || self.max_representations as usize > MAX_VISUAL_REPRESENTATIONS
        {
            return Err(VisualError::Methodology("identity, definition hash or limits"));
        }
        let mut kinds = BTreeSet::new();
        if self.classifications.len() != 5 || self.classifications.iter().any(|item| {
            !kinds.insert(item.kind) || !canonical_text(&item.description, 1000)
        }) {
            return Err(VisualError::Methodology("classification definitions"));
        }
        Ok(())
    }

    pub fn definition_bytes(&self) -> Vec<u8> {
        let mut methodology = self.clone();
        methodology.definition_sha256.clear();
        methodology.classifications.sort_unstable_by_key(|item| item.kind);
        wire::VisualMethodology::from(methodology).encode_to_vec()
    }
}

impl VisualFamily {
    pub fn validate(&self) -> Result<(), VisualError> {
        if !checksum(&self.family_id)
            || !canonical_text(&self.label, MAX_FAMILY_LABEL_CHARS)
            || !canonical_text(&self.definition, MAX_FAMILY_DEFINITION_CHARS)
            || self.aliases.len() > MAX_FAMILY_ALIASES
            || self.aliases.iter().any(|alias| !canonical_text(alias, MAX_FAMILY_LABEL_CHARS))
        {
            return Err(VisualError::Family(self.family_id.clone()));
        }
        self.provenance.validate()
    }
}

impl VisualRepresentation {
    pub fn validate(&self, families: &BTreeSet<&str>) -> Result<(), VisualError> {
        if !checksum(&self.representation_id)
            || !canonical_text(&self.visual_subject, MAX_VISUAL_SUBJECT_CHARS)
            || self.family_ids.len() > MAX_VISUAL_FAMILIES
        {
            return Err(VisualError::Representation("invalid shared representation"));
        }
        let mut seen = BTreeSet::new();
        for id in &self.family_ids {
            if !families.contains(id.as_str()) || !seen.insert(id.as_str()) {
                return Err(VisualError::Family(id.clone()));
            }
        }
        self.provenance.validate()
    }
}

impl VisualAssessment {
    pub(super) fn validate(
        &self,
        methodology: &VisualMethodology,
        representations: &BTreeMap<&str, &VisualRepresentation>,
    ) -> Result<(), VisualError> {
        if self.methodology_id != methodology.methodology_id
            || self.version != methodology.version
            || !checksum(&self.input_sha256)
            || !canonical_text(&self.rationale, MAX_VISUAL_RATIONALE_CHARS)
            || self.representations.len() > methodology.max_representations as usize
            || !self.outcome.accepts_count(self.representations.len())
        {
            return Err(VisualError::Representation("assessment identity, outcome or limits"));
        }
        self.provenance.validate()?;
        let mut ids = BTreeSet::new();
        let mut ranks = BTreeSet::new();
        for link in &self.representations {
            let record = representations.get(link.representation_id.as_str()).ok_or(
                VisualError::Representation("unknown representation"),
            )?;
            if !ids.insert(link.representation_id.as_str())
                || link.rank == 0
                || link.rank as usize > self.representations.len()
                || !ranks.insert(link.rank)
                || !canonical_text(&link.rationale, MAX_VISUAL_RATIONALE_CHARS)
                || (link.interpretation == VisualInterpretation::Standalone
                    && (record.representation_kind == RepresentationKind::Metaphor
                        || record.family_ids.is_empty()))
            {
                return Err(VisualError::Representation("invalid assessment membership"));
            }
        }
        Ok(())
    }
}

impl VisualDataset {
    pub fn canonicalize(&mut self) {
        self.methodology.classifications.sort_unstable_by_key(|item| item.kind);
        self.families.sort_unstable_by(|left, right| left.family_id.cmp(&right.family_id));
        self.representations.sort_unstable_by(|left, right| left.representation_id.cmp(&right.representation_id));
        self.assessments.sort_unstable_by_key(|record| (record.entry_id, record.sense_id));
        for family in &mut self.families {
            family.aliases.sort_unstable();
        }
        for record in &mut self.representations {
            record.family_ids.sort_unstable();
        }
        for assessment in &mut self.assessments {
            assessment.representations.sort_unstable_by_key(|link| link.rank);
        }
    }

    pub(crate) fn is_canonical_order(&self) -> bool {
        self.methodology.classifications.is_sorted_by_key(|item| item.kind)
            && self.families.is_sorted_by(|left, right| left.family_id <= right.family_id)
            && self.families.iter().all(|family| family.aliases.is_sorted())
            && self.representations.is_sorted_by(|left, right| left.representation_id <= right.representation_id)
            && self.representations.iter().all(|record| record.family_ids.is_sorted())
            && self.assessments.is_sorted_by_key(|record| (record.entry_id, record.sense_id))
            && self.assessments.iter().all(|record| record.representations.is_sorted_by_key(|link| link.rank))
    }

    pub fn validate(&self, entries: &[LexicalEntry]) -> Result<(), VisualError> {
        self.methodology.validate()?;
        let mut families = BTreeSet::new();
        let mut names = BTreeSet::new();
        for family in &self.families {
            family.validate()?;
            if !families.insert(family.family_id.as_str())
                || !names.insert(normalized_label(&family.label))
                || family.aliases.iter().any(|alias| !names.insert(normalized_label(alias)))
            {
                return Err(VisualError::Family(family.family_id.clone()));
            }
        }
        let mut representations = BTreeMap::new();
        let mut subjects = BTreeSet::new();
        for record in &self.representations {
            record.validate(&families)?;
            if representations.insert(record.representation_id.as_str(), record).is_some()
                || !subjects.insert((record.representation_kind, record.visual_subject.as_str()))
            {
                return Err(VisualError::Representation("duplicate shared representation"));
            }
        }
        let entries: BTreeMap<_, _> = entries.iter().map(|entry| (entry.id, entry)).collect();
        let mut senses = BTreeSet::new();
        for assessment in &self.assessments {
            assessment.validate(&self.methodology, &representations)?;
            if !senses.insert(assessment.sense_id) {
                return Err(VisualError::Representation("duplicate sense assessment"));
            }
            if !entries.get(&assessment.entry_id).is_some_and(|entry| {
                entry.senses.iter().any(|sense| sense.id == assessment.sense_id)
            }) {
                return Err(VisualError::Target {
                    entry_id: assessment.entry_id.get(),
                    sense_id: assessment.sense_id.get(),
                });
            }
        }
        Ok(())
    }

    pub fn definition_bytes(&self) -> Vec<u8> {
        self.methodology.definition_bytes()
    }

    pub fn verify_fingerprints(
        &self,
        entries: &[LexicalEntry],
        sha256: impl Fn(&[u8]) -> String,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<(), VisualError> {
        let stale = self.stale_senses(entries, sha256, normalize_pronunciation)?;
        if let Some(sense) = stale.first() {
            return Err(VisualError::Stale(sense.get()));
        }
        Ok(())
    }

    pub fn stale_senses(
        &self,
        entries: &[LexicalEntry],
        sha256: impl Fn(&[u8]) -> String,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<BTreeSet<SenseId>, VisualError> {
        self.validate(entries)?;
        if sha256(&self.definition_bytes()) != self.methodology.definition_sha256 {
            return Err(VisualError::Methodology("definition fingerprint mismatch"));
        }
        for family in &self.families {
            if sha256(&VisualFamily::identity_bytes(&family.label)) != family.family_id {
                return Err(VisualError::Family(family.family_id.clone()));
            }
        }
        for record in &self.representations {
            if sha256(&VisualRepresentation::identity_bytes(record.representation_kind, &record.visual_subject)) != record.representation_id {
                return Err(VisualError::Representation("representation identity mismatch"));
            }
        }
        let entries: BTreeMap<_, _> = entries.iter().map(|entry| (entry.id, entry)).collect();
        let mut stale = BTreeSet::new();
        for assessment in &self.assessments {
            let entry = entries.get(&assessment.entry_id).ok_or(VisualError::Target {
                entry_id: assessment.entry_id.get(),
                sense_id: assessment.sense_id.get(),
            })?;
            let input = VisualInput::from_entry(entry, assessment.sense_id, &self.methodology, &normalize_pronunciation)?;
            if sha256(&input.fingerprint_bytes()) != assessment.input_sha256 {
                stale.insert(assessment.sense_id);
            }
        }
        Ok(stale)
    }

    pub fn retain_reviewed(&mut self) {
        self.families.retain(|family| family.review_status == ReviewStatus::Reviewed);
        let families: BTreeSet<_> = self.families.iter().map(|family| family.family_id.as_str()).collect();
        self.representations.retain(|record| {
            record.review_status == ReviewStatus::Reviewed
                && record.family_ids.iter().all(|id| families.contains(id.as_str()))
        });
        let representations: BTreeSet<_> = self.representations.iter().map(|record| record.representation_id.as_str()).collect();
        self.assessments.retain_mut(|assessment| {
            if assessment.review_status != ReviewStatus::Reviewed {
                return false;
            }
            assessment.representations.retain(|link| {
                link.review_status == ReviewStatus::Reviewed
                    && representations.contains(link.representation_id.as_str())
            });
            assessment.representations.sort_unstable_by_key(|link| link.rank);
            for (index, link) in assessment.representations.iter_mut().enumerate() {
                link.rank = index as u32 + 1;
            }
            assessment.outcome == VisualAssessmentOutcome::NotRepresentable
                || !assessment.representations.is_empty()
        });
    }
}
