use serde::Deserialize;
use serde_json::{Value, json};
use zipeek_data_protocol::{ModelProvenance, LexicalEntryId, SenseId, ReviewStatus};
use zipeek_data_protocol::difficulty::*;

use crate::native::QueryParameters;
use crate::refinement::{Attribution, Claim, DifficultyAssessmentDetails, RefinementCapability, RefinementOutcome, RefinementTarget, VocabularyDifficultyCoverage};
use super::super::{NativeRefinementError, RefinementRepository, error::invalid, sql as refinement_sql};
use super::{context::target_key, sql};

#[derive(Deserialize)]
struct AssessmentHeader {
    framework_id: String,
    version: u32,
    input_sha256: Option<String>,
    input_current: bool,
    review_status: ReviewStatus,
    model_provider: Option<String>,
    model_name: Option<String>,
    assessed_weight: u8,
    score_hundredths: Option<u16>,
    level: Option<u8>,
}

#[derive(Deserialize)]
struct ExistingInput {
    sense_id: Option<u32>,
    input_sha256: Option<String>,
    input_current: bool,
}

impl RefinementRepository<'_> {
    pub(super) fn assessment_details(&self, entry_id: u32, sense_id: Option<u32>) -> Result<Option<DifficultyAssessmentDetails>, NativeRefinementError> {
        let mut rows = self.read::<AssessmentHeader>(sql::DETAILS, QueryParameters::new(&[&entry_id, &sense_id]))?;
        if rows.len() > 1 {
            return Err(invalid("duplicate vocabulary assessment"));
        }
        let Some(row) = rows.pop() else { return Ok(None); };
        let metrics = self.read(sql::DETAIL_METRICS, QueryParameters::new(&[&target_key(entry_id, sense_id)]))?;
        Ok(Some(DifficultyAssessmentDetails {
            framework_id: row.framework_id,
            version: row.version,
            input_sha256: row.input_sha256,
            input_current: row.input_current,
            review_status: row.review_status,
            model_provider: row.model_provider,
            model_name: row.model_name,
            assessed_weight: row.assessed_weight,
            score_hundredths: row.score_hundredths,
            level: row.level,
            metrics,
        }))
    }

    pub(in crate::native::refinement) fn difficulty_details(&self, key: &str) -> Result<Option<DifficultyAssessmentDetails>, NativeRefinementError> {
        let Some((RefinementCapability::Difficulty, target)) = RefinementTarget::parse_key(key) else { return Ok(None); };
        let (entry_id, sense_id) = target.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
        self.assessment_details(entry_id, sense_id)
    }

    pub(in crate::native::refinement) fn difficulty_coverage(&self) -> Result<Option<VocabularyDifficultyCoverage>, NativeRefinementError> {
        let mut rows = self.read(sql::COVERAGE, QueryParameters::EMPTY)?;
        if rows.len() > 1 {
            return Err(invalid("duplicate vocabulary difficulty coverage"));
        }
        Ok(rows.pop())
    }

    pub(in crate::native::refinement) fn prepare_difficulty(&self) -> Result<(), NativeRefinementError> {
        self.vocabulary_methodology()?;
        self.transaction(|| {
            let entry_id: Option<u32> = None;
            self.execute(sql::SEED_JOBS, QueryParameters::new(&[&entry_id]))?;
            self.execute(sql::DEFER_REVIEWED, QueryParameters::new(&[&entry_id]))?;
            self.execute(sql::REQUEUE_STALE_COMPLETED, QueryParameters::EMPTY)?;
            self.execute(sql::REQUEUE_CURRENT_DEFERRED, QueryParameters::new(&[&entry_id]))
        })
    }

    pub(in crate::native::refinement) fn invalidate_difficulty(&self, entry_id: u32) -> Result<(), NativeRefinementError> {
        if self.rows(sql::FRAMEWORK_EXISTS, QueryParameters::EMPTY)?.is_empty() {
            return Ok(());
        }
        let existing = self.read::<ExistingInput>(sql::EXISTING_INPUTS, QueryParameters::new(&[&entry_id]))?;
        if !existing.is_empty() {
            let methodology = self.vocabulary_methodology()?;
            for assessment in existing {
                let current = if let Some(digest) = assessment.input_sha256 {
                    let context = VocabularyDifficultyContext {
                        methodology: methodology.clone(),
                        input: self.vocabulary_input(entry_id, assessment.sense_id)?,
                    };
                    self.difficulty_digest(&context.fingerprint_input())? == digest
                } else {
                    false
                };
                if current != assessment.input_current {
                    self.execute(sql::SET_CURRENT, QueryParameters::new(&[&current, &entry_id, &assessment.sense_id]))?;
                }
            }
        }
        self.execute(sql::REQUEUE_CHANGED_ENTRY, QueryParameters::new(&[&entry_id]))?;
        self.execute(sql::SEED_JOBS, QueryParameters::new(&[&Some(entry_id)]))?;
        self.execute(sql::DEFER_REVIEWED, QueryParameters::new(&[&Some(entry_id)]))?;
        self.execute(sql::REQUEUE_CURRENT_DEFERRED, QueryParameters::new(&[&Some(entry_id)]))
    }

    pub(in crate::native::refinement) fn confirm_current_difficulty(
        &self,
        claim: &Claim,
    ) -> Result<(), NativeRefinementError> {
        let research = self.difficulty_research(claim)?;
        if !research.existing.is_some_and(|assessment| assessment.input_current) {
            return Err(NativeRefinementError::Conflict);
        }
        let (entry_id, sense_id) = claim.target_identity.entry_sense_ids()
            .ok_or(NativeRefinementError::Conflict)?;
        self.execute(sql::SET_CURRENT, QueryParameters::new(&[&true, &entry_id, &sense_id]))
    }

    pub(in crate::native::refinement) fn commit_difficulty(
        &self,
        claim: &Claim,
        input_sha256: &str,
        drafts: DifficultyMetricDrafts,
        attribution: Attribution,
        latency_ms: u64,
    ) -> Result<Value, NativeRefinementError> {
        if attribution.contract != VOCABULARY_DIFFICULTY_CONTRACT || !attribution.supplementary.is_empty() {
            return Err(invalid("invalid difficulty attribution"));
        }
        self.transaction(|| {
            let context = self.difficulty_context(claim)?;
            let digest = self.difficulty_digest(&context.fingerprint_input())?;
            if digest != input_sha256 {
                return Err(NativeRefinementError::Conflict);
            }
            let (entry_id, sense_id) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
            let existing = self.assessment_details(entry_id, sense_id)?;
            if existing.as_ref().is_some_and(DifficultyAssessmentDetails::reviewed) {
                return Err(NativeRefinementError::Protected);
            }
            if existing.as_ref().is_some_and(|value| value.input_sha256.as_deref() == Some(input_sha256)) {
                return Err(NativeRefinementError::Conflict);
            }
            let target = DifficultyTarget::Vocabulary {
                entry_id: LexicalEntryId::new(entry_id).map_err(invalid)?,
                sense_id: sense_id.map(SenseId::new).transpose().map_err(invalid)?,
            };
            let proposal_sha256 = self.difficulty_digest(&drafts)?;
            let assessment = vocabulary_assessment(&context.methodology, target, drafts, ModelProvenance {
                provider: attribution.provider.clone(),
                model: attribution.model.clone(),
            }, digest, proposal_sha256).map_err(invalid)?;
            let score = context.methodology.assessment_score(&assessment).map_err(invalid)?;
            let key = target_key(entry_id, sense_id);
            let weight = u32::from(score.assessed_weight);
            let hundredths = score.hundredths.map(u32::from);
            let level = score.level.map(u32::from);
            if existing.is_some() {
                self.execute(sql::REPLACE_PENDING, QueryParameters::new(&[
                    &key, &attribution.provider, &attribution.model, &assessment.proposal_sha256,
                    &assessment.input_sha256, &assessment.editorial_note, &weight, &hundredths, &level,
                ]))?;
            } else {
                self.execute(sql::INSERT_ASSESSMENT, QueryParameters::new(&[
                    &key, &entry_id, &sense_id, &attribution.provider, &attribution.model,
                    &assessment.proposal_sha256, &assessment.input_sha256, &assessment.editorial_note,
                    &weight, &hundredths, &level,
                ]))?;
            }
            for (metric, value) in &assessment.scores {
                self.execute(sql::UPSERT_VALUE, QueryParameters::new(&[
                    &key, metric, &value.map(u32::from), &assessment.rationale.get(metric).map(String::as_str),
                ]))?;
            }
            let payload = serde_json::to_string(&assessment)?;
            self.execute(refinement_sql::INSERT_EVENT, QueryParameters::new(&[&claim.target, &claim.attempt, &"difficulty_assessment", &payload]))?;
            self.execute(refinement_sql::PRUNE_EVENTS, QueryParameters::EMPTY)?;
            self.execute(refinement_sql::COMPLETE_JOB, QueryParameters::new(&[&claim.target]))?;
            self.execute(refinement_sql::COMPLETE_ATTEMPT, QueryParameters::new(&[
                &latency_ms, &attribution.provider, &attribution.model, &attribution.reasoning,
                &attribution.contract, &RefinementOutcome::Modified.code(), &assessment.editorial_note,
                &claim.target, &claim.attempt,
            ]))?;
            Ok(json!({"committed":true,"assessed_weight":weight,"review_status":"pending"}))
        })
    }
}
