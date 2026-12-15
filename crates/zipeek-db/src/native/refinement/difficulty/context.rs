use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use zipeek_data_protocol::{EntryKind, ExpressionSubtype, FormKind};
use zipeek_data_protocol::difficulty::*;

use crate::native::{QueryParameter, QueryParameters};
use crate::refinement::{Claim, DifficultyResearch, RefinementCapability};
use super::super::{NativeRefinementError, RefinementRepository, error::invalid, sql as refinement_sql};
use super::sql;

#[derive(Deserialize)]
struct MetricRow {
    id: String,
    weight: u8,
    assessment_method: AssessmentMethod,
    description: String,
}

#[derive(Deserialize)]
struct RubricRow {
    metric_id: String,
    score: u8,
    description: String,
}

#[derive(Deserialize)]
struct CalibrationRow {
    example_order: u32,
    display: String,
    meaning: String,
    rationale: String,
}

#[derive(Deserialize)]
struct CalibrationValue {
    example_order: u32,
    metric_id: String,
    score: Option<u8>,
}

#[derive(Deserialize)]
struct CalibrationStatus {
    status: String,
}

#[derive(Deserialize)]
struct EntryRow {
    simplified: String,
    traditional: String,
    pinyin: String,
    kind: EntryKind,
    expression_subtype: Option<ExpressionSubtype>,
    literal_gloss: Option<String>,
}

#[derive(Deserialize)]
struct FormRow {
    form_order: u32,
    kind: FormKind,
    simplified: String,
    traditional: String,
    pinyin: String,
}

#[derive(Deserialize)]
struct FormSenseRow {
    form_order: u32,
    sense_id: u32,
}

#[derive(Deserialize)]
struct DigestRow {
    digest: String,
}

#[derive(Deserialize)]
struct RevisionRow {
    revision: u64,
}

pub(super) fn target_key(entry_id: u32, sense_id: Option<u32>) -> String {
    format!("{}:{}", entry_id, sense_id.unwrap_or(0))
}

impl RefinementRepository<'_> {
    pub(super) fn vocabulary_methodology(&self) -> Result<VocabularyDifficultyMethodology, NativeRefinementError> {
        let framework = self.read_one(sql::FRAMEWORK, QueryParameters::EMPTY)?;
        let levels = self.read(sql::LEVELS, QueryParameters::EMPTY)?;
        let mut rubrics = BTreeMap::<String, Vec<DifficultyRubric>>::new();
        for row in self.read::<RubricRow>(sql::RUBRICS, QueryParameters::EMPTY)? {
            rubrics.entry(row.metric_id).or_default().push(DifficultyRubric { score: row.score, description: row.description });
        }
        let metrics = self.read::<MetricRow>(sql::METRICS, QueryParameters::EMPTY)?.into_iter().map(|row| {
            DifficultyMetric {
                rubric: rubrics.remove(&row.id).unwrap_or_default(),
                id: row.id,
                weight: row.weight,
                assessment_method: row.assessment_method,
                description: row.description,
            }
        }).collect();
        if !rubrics.is_empty() {
            return Err(invalid("difficulty rubric without metric"));
        }
        let mut calibration_values = BTreeMap::<u32, BTreeMap<String, Option<u8>>>::new();
        for value in self.read::<CalibrationValue>(sql::CALIBRATION_VALUES, QueryParameters::EMPTY)? {
            calibration_values.entry(value.example_order).or_default().insert(value.metric_id, value.score);
        }
        let examples = self.read::<CalibrationRow>(sql::CALIBRATION_EXAMPLES, QueryParameters::EMPTY)?.into_iter().map(|row| {
            DifficultyExample {
                entity_type: DifficultyEntity::Vocabulary,
                display: row.display,
                meaning: row.meaning,
                rationale: row.rationale,
                scores: calibration_values.remove(&row.example_order).unwrap_or_default(),
            }
        }).collect();
        if !calibration_values.is_empty() {
            return Err(invalid("difficulty calibration values without example"));
        }
        let status = self.read_one::<CalibrationStatus>(sql::CALIBRATION_STATUS, QueryParameters::EMPTY)?.status;
        let methodology = VocabularyDifficultyMethodology {
            framework,
            levels,
            definition: DifficultyMetrics { entity_type: DifficultyEntity::Vocabulary, metrics },
            calibration: DifficultyCalibration { status, examples },
        };
        methodology.validate().map_err(invalid)?;
        Ok(methodology)
    }

    pub(super) fn vocabulary_input(&self, entry_id: u32, sense_id: Option<u32>) -> Result<VocabularyDifficultyInput, NativeRefinementError> {
        let parameters = [&entry_id as &dyn QueryParameter];
        let header: EntryRow = self.read_one(sql::ENTRY, QueryParameters::new(&parameters))?;
        let senses = self.senses(entry_id)?;
        let sense_index = |id: u32| senses.iter().position(|sense| sense.id == Some(id)).ok_or(NativeRefinementError::Conflict);
        let selected_sense_index = sense_id.map(sense_index).transpose()?;
        let mut form_senses = BTreeMap::<u32, Vec<usize>>::new();
        for row in self.read::<FormSenseRow>(sql::FORM_SENSES, QueryParameters::new(&parameters))? {
            form_senses.entry(row.form_order).or_default().push(sense_index(row.sense_id)?);
        }
        let forms = self.read::<FormRow>(sql::FORMS, QueryParameters::new(&parameters))?.into_iter().map(|row| VocabularyDifficultyForm {
            kind: row.kind,
            simplified: row.simplified,
            traditional: row.traditional,
            pinyin: row.pinyin,
            sense_indices: form_senses.remove(&row.form_order).unwrap_or_default(),
        }).collect();
        if !form_senses.is_empty() {
            return Err(invalid("difficulty form sense without form"));
        }
        let mut input = VocabularyDifficultyInput {
            simplified: header.simplified,
            traditional: header.traditional,
            pinyin: header.pinyin,
            kind: header.kind,
            expression_subtype: header.expression_subtype,
            literal_gloss: header.literal_gloss,
            forms,
            senses: senses.into_iter().map(|sense| VocabularyDifficultySense {
                glosses: sense.glosses,
                definition: sense.definition,
                definition_zh: sense.definition_zh,
                parts_of_speech: sense.parts_of_speech,
                category_ids: sense.category_ids,
                qualifiers: sense.qualifiers,
                regions: sense.regions,
                usage_note: sense.usage_note,
            }).collect(),
            selected_sense_index,
        };
        input.canonicalize();
        input.validate().map_err(invalid)?;
        Ok(input)
    }

    pub(super) fn difficulty_digest(&self, input: &impl Serialize) -> Result<String, NativeRefinementError> {
        let serialized = serde_json::to_string(input)?;
        let row: DigestRow = self.read_one(sql::DIGEST, QueryParameters::new(&[&serialized]))?;
        Ok(row.digest)
    }

    pub(super) fn difficulty_context(&self, claim: &Claim) -> Result<VocabularyDifficultyContext, NativeRefinementError> {
        if claim.capability != RefinementCapability::Difficulty {
            return Err(NativeRefinementError::Conflict);
        }
        self.claim_matches(claim)?;
        let (entry_id, sense_id) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
        let revision = self.read_one::<RevisionRow>(refinement_sql::ENTRY_REVISION, QueryParameters::new(&[&entry_id]))?.revision;
        if revision != claim.revision {
            return Err(NativeRefinementError::Conflict);
        }
        Ok(VocabularyDifficultyContext {
            methodology: self.vocabulary_methodology()?,
            input: self.vocabulary_input(entry_id, sense_id)?,
        })
    }

    pub(in crate::native::refinement) fn difficulty_research(&self, claim: &Claim) -> Result<DifficultyResearch, NativeRefinementError> {
        let context = self.difficulty_context(claim)?;
        let input_sha256 = self.difficulty_digest(&context.fingerprint_input())?;
        let (entry_id, sense_id) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
        let mut existing = self.assessment_details(entry_id, sense_id)?;
        if let Some(assessment) = &mut existing {
            assessment.input_current = assessment.input_sha256.as_deref() == Some(input_sha256.as_str());
        }
        Ok(DifficultyResearch { context, input_sha256, existing })
    }
}
