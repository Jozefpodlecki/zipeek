use serde_json::{Value, json};
use zipeek_data_protocol::*;
use zipeek_data_protocol::visual::*;

use crate::native::QueryParameters;
use crate::refinement::*;
use super::super::{NativeRefinementError, RefinementRepository, error::invalid, sql as refinement_sql};
use super::sql;

impl RefinementRepository<'_> {
    pub(in crate::native::refinement) fn prepare_visual(&self) -> Result<(), NativeRefinementError> {
        self.pinned_visual_methodology()?;
        self.transaction(|| self.reconcile_visual_jobs(None))
    }

    pub(in crate::native::refinement) fn reconcile_visual_jobs(&self, entry_id: Option<u32>) -> Result<(), NativeRefinementError> {
        self.execute(sql::SEED_JOBS, QueryParameters::new(&[&entry_id]))?;
        self.execute(sql::RECONCILE_JOBS, QueryParameters::new(&[&entry_id]))
    }

    pub(in crate::native::refinement) fn visual_claim_research(&self, claim: &Claim) -> Result<super::VisualResearch, NativeRefinementError> {
        self.transaction(|| self.visual_claim_research_in_transaction(claim))
    }

    pub(in crate::native::refinement) fn visual_claim_research_in_transaction(&self, claim: &Claim) -> Result<super::VisualResearch, NativeRefinementError> {
        self.claim_matches(claim)?;
        let (entry, sense) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
        let sense = sense.ok_or(NativeRefinementError::Conflict)?;
        self.visual_research_in_transaction(LexicalEntryId::new(entry).map_err(invalid)?, SenseId::new(sense).map_err(invalid)?)
    }

    pub(in crate::native::refinement) fn commit_visual_job(&self, claim: &Claim, digest: &str, draft: VisualAssessmentDraft,
        attribution: Attribution, latency_ms: u64) -> Result<Value, NativeRefinementError> {
        if attribution.contract != VISUAL_INPUT_CONTRACT || !attribution.supplementary.is_empty() {
            return Err(invalid("invalid visual attribution"));
        }
        self.transaction(|| {
            self.claim_matches(claim)?;
            let (entry, sense) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
            let sense = sense.ok_or(NativeRefinementError::Conflict)?;
            let research = self.visual_research_in_transaction(LexicalEntryId::new(entry).map_err(invalid)?, SenseId::new(sense).map_err(invalid)?)?;
            if research.revision != claim.revision || research.input_sha256 != digest {
                return Err(NativeRefinementError::Conflict);
            }
            if draft.representations.iter().flat_map(|representation| &representation.existing_family_ids)
                .any(|id| !research.family_ids.contains(id)) {
                return Err(invalid("visual proposal uses a family outside discovery"));
            }
            let mut bytes = serde_json::to_vec_pretty(&draft)?;
            bytes.push(b'\n');
            let proposal = VisualProposal {
                entry_id: research.entry.id, sense_id: SenseId::new(sense).map_err(invalid)?,
                input_sha256: digest.into(), proposal_sha256: self.visual_digest(&bytes)?,
                model_provenance: ModelProvenance { provider: attribution.provider.clone(), model: attribution.model.clone() }, draft,
            };
            let assessment = self.commit_visual_proposal_in_transaction(claim.revision, &proposal)?;
            self.execute(refinement_sql::INSERT_EVENT, QueryParameters::new(&[
                &claim.target, &claim.attempt, &"visual_assessment", &serde_json::to_string(&assessment)?,
            ]))?;
            self.execute(refinement_sql::PRUNE_EVENTS, QueryParameters::EMPTY)?;
            self.execute(refinement_sql::COMPLETE_JOB, QueryParameters::new(&[&claim.target]))?;
            self.execute(refinement_sql::COMPLETE_ATTEMPT, QueryParameters::new(&[
                &latency_ms, &attribution.provider, &attribution.model, &attribution.reasoning,
                &attribution.contract, &RefinementOutcome::Modified.code(), &assessment.rationale,
                &claim.target, &claim.attempt,
            ]))?;
            Ok(json!({"committed":true}))
        })
    }
}
