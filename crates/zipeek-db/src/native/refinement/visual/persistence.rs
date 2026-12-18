use std::collections::BTreeSet;

use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::ReviewStatus;
use zipeek_data_protocol::visual::*;

use crate::dictionary::*;
use crate::native::QueryParameters;
use super::super::{NativeRefinementError, RefinementRepository, error::invalid};
use super::{VisualResearch, sql};

impl RefinementRepository<'_> {
    fn proposal_registry(
        &self,
        research: &VisualResearch,
        proposal: &VisualProposal,
    ) -> Result<VisualDataset, NativeRefinementError> {
        proposal.draft.validate_shape(&research.methodology)?;
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut subject_ids = BTreeSet::new();
        for depiction in &proposal.draft.representations {
            ids.extend(depiction.existing_family_ids.iter().cloned());
            for family in &depiction.proposed_families {
                names.insert(VisualFamily::normalized_label(&family.label));
                ids.insert(self.visual_digest(&VisualFamily::identity_bytes(&family.label))?);
            }
            subject_ids.insert(self.visual_digest(&VisualRepresentation::identity_bytes(
                depiction.representation_kind, &depiction.visual_subject,
            ))?);
        }
        let families = self.read_visual_records(&visual_families_for_proposal_sql(),
            QueryParameters::new(&[&serde_json::to_string(&ids)?, &serde_json::to_string(&names)?]))?;
        let representations = self.read_visual_records(&visual_representations_by_id_sql(),
            QueryParameters::new(&[&serde_json::to_string(&subject_ids)?]))?;
        Ok(VisualDataset {
            methodology: research.methodology.clone(),
            families,
            representations,
            assessments: Vec::new(),
        })
    }

    pub fn commit_visual_proposal(
        &self,
        expected_revision: u64,
        proposal: &VisualProposal,
    ) -> Result<VisualAssessment, NativeRefinementError> {
        self.transaction(|| self.commit_visual_proposal_in_transaction(expected_revision, proposal))
    }

    pub(super) fn commit_visual_proposal_in_transaction(
        &self,
        expected_revision: u64,
        proposal: &VisualProposal,
    ) -> Result<VisualAssessment, NativeRefinementError> {
        let research = self.visual_research_in_transaction(proposal.entry_id, proposal.sense_id)?;
        if research.revision != expected_revision || research.input_sha256 != proposal.input_sha256 {
            return Err(NativeRefinementError::Conflict);
        }
        if let Some(existing) = &research.existing {
            if existing.review_status == ReviewStatus::Reviewed
                || existing.representations.iter().any(|link| link.association.review_status == ReviewStatus::Reviewed)
            {
                return Err(NativeRefinementError::Protected);
            }
            if existing.input_current {
                return Err(NativeRefinementError::Conflict);
            }
        }
        let mut proposal_bytes = serde_json::to_vec_pretty(&proposal.draft)?;
        proposal_bytes.push(b'\n');
        if self.visual_digest(&proposal_bytes)? != proposal.proposal_sha256 {
            return Err(invalid("visual proposal fingerprint mismatch"));
        }
        let mut data = self.proposal_registry(&research, proposal)?;
        let family_count = data.families.len();
        let subject_count = data.representations.len();
        data.try_apply_proposal(&research.entry, proposal,
            |bytes| self.visual_digest(bytes), normalize_pronunciation)?;
        let assessment = data.assessments.pop().ok_or_else(|| invalid("missing admitted visual assessment"))?;
        let model = &proposal.model_provenance;
        for family in &data.families[family_count..] {
            self.execute(sql::INSERT_FAMILY, QueryParameters::new(&[
                &family.family_id, &family.label, &VisualFamily::normalized_label(&family.label),
                &family.definition, &model.provider, &model.model, &proposal.proposal_sha256,
            ]))?;
        }
        for representation in &data.representations[subject_count..] {
            self.execute(sql::INSERT_SUBJECT, QueryParameters::new(&[
                &representation.representation_id, &(representation.representation_kind as u32),
                &representation.visual_subject, &model.provider, &model.model, &proposal.proposal_sha256,
            ]))?;
            for family_id in &representation.family_ids {
                self.execute(sql::INSERT_FAMILY_MEMBER, QueryParameters::new(&[
                    &representation.representation_id, family_id,
                ]))?;
            }
        }
        self.write_visual_assessment(&assessment, proposal, research.existing.is_some())?;
        Ok(assessment)
    }

    fn write_visual_assessment(
        &self,
        assessment: &VisualAssessment,
        proposal: &VisualProposal,
        replace: bool,
    ) -> Result<(), NativeRefinementError> {
        let model = &proposal.model_provenance;
        let method = &assessment.methodology_id;
        let version = assessment.version;
        let sense_id = assessment.sense_id.get();
        if replace {
            self.execute(sql::DELETE_PENDING_LINKS, QueryParameters::new(&[method, &version, &sense_id]))?;
            self.execute(sql::REPLACE_OUTCOME, QueryParameters::new(&[
                method, &version, &sense_id, &(assessment.outcome as u32),
            ]))?;
            self.execute(sql::REPLACE_PENDING, QueryParameters::new(&[
                method, &version, &sense_id,
                &assessment.rationale, &assessment.input_sha256, &model.provider, &model.model,
                &proposal.proposal_sha256,
            ]))?;
        } else {
            self.execute(sql::INSERT_ASSESSMENT, QueryParameters::new(&[
                method, &version, &assessment.entry_id.get(), &sense_id,
                &assessment.rationale, &assessment.input_sha256,
                &model.provider, &model.model, &proposal.proposal_sha256,
            ]))?;
            self.execute(sql::INSERT_RESULT, QueryParameters::new(&[
                method, &version, &sense_id, &(assessment.outcome as u32),
            ]))?;
        }
        for link in &assessment.representations {
            self.execute(sql::INSERT_LINK, QueryParameters::new(&[
                method, &version, &sense_id, &link.representation_id,
                &(link.interpretation as u32), &link.rationale, &link.rank,
            ]))?;
        }
        Ok(())
    }
}
