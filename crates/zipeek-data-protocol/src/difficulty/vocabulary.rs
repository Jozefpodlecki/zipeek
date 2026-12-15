use super::*;
use crate::{EntryKind, ExpressionSubtype, FormKind, GrammaticalClass, LexicalEntry, UsageQualifier};

pub const VOCABULARY_DIFFICULTY_CONTRACT: &str = "zdf-vocabulary-assessment-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyDifficultyForm {
    pub kind: FormKind,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub sense_indices: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyDifficultySense {
    pub glosses: Vec<String>,
    pub definition: Option<String>,
    pub definition_zh: Option<String>,
    pub parts_of_speech: Vec<GrammaticalClass>,
    pub category_ids: Vec<u32>,
    pub qualifiers: Vec<UsageQualifier>,
    pub regions: Vec<String>,
    pub usage_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyDifficultyInput {
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub kind: EntryKind,
    pub expression_subtype: Option<ExpressionSubtype>,
    pub literal_gloss: Option<String>,
    pub forms: Vec<VocabularyDifficultyForm>,
    pub senses: Vec<VocabularyDifficultySense>,
    pub selected_sense_index: Option<usize>,
}

impl VocabularyDifficultyInput {
    pub fn from_entry(
        entry: &LexicalEntry,
        selected_sense: Option<SenseId>,
        normalize_pinyin: impl Fn(&str) -> String,
    ) -> Result<Self, DifficultyError> {
        let sense_index = |id: SenseId| {
            entry.senses.iter().position(|sense| sense.id == id)
                .ok_or(DifficultyError::Assessment("sense does not belong to entry"))
        };
        let mut input = Self {
            simplified: entry.simplified.clone(),
            traditional: entry.traditional.clone(),
            pinyin: normalize_pinyin(&entry.pinyin),
            kind: entry.kind,
            expression_subtype: entry.expression_subtype,
            literal_gloss: entry.literal_gloss.clone(),
            forms: entry.forms.iter().map(|form| {
                Ok(VocabularyDifficultyForm {
                    kind: form.kind,
                    simplified: form.simplified.clone(),
                    traditional: form.traditional.clone(),
                    pinyin: normalize_pinyin(&form.pinyin),
                    sense_indices: form.sense_ids.iter().copied().map(sense_index).collect::<Result<_, _>>()?,
                })
            }).collect::<Result<_, DifficultyError>>()?,
            senses: entry.senses.iter().map(|sense| VocabularyDifficultySense {
                glosses: sense.glosses.clone(),
                definition: sense.definition.clone(),
                definition_zh: sense.definition_zh.clone(),
                parts_of_speech: sense.parts_of_speech.clone(),
                category_ids: sense.category_ids.iter().map(|id| id.get()).collect(),
                qualifiers: sense.qualifiers.clone(),
                regions: sense.regions.clone(),
                usage_note: sense.usage_note.clone(),
            }).collect(),
            selected_sense_index: selected_sense.map(sense_index).transpose()?,
        };
        input.canonicalize();
        input.validate()?;
        Ok(input)
    }

    pub fn canonicalize(&mut self) {
        for sense in &mut self.senses {
            sense.parts_of_speech.sort_unstable_by_key(|value| *value as i32);
            sense.category_ids.sort_unstable();
            sense.qualifiers.sort_unstable_by_key(|value| *value as i32);
            sense.regions.sort_unstable();
        }
        for form in &mut self.forms {
            form.sense_indices.sort_unstable();
        }
    }

    pub fn validate(&self) -> Result<(), DifficultyError> {
        if self.senses.is_empty()
            || self.selected_sense_index.is_some_and(|index| index >= self.senses.len())
            || self.forms.iter().any(|form| form.sense_indices.iter().any(|index| *index >= self.senses.len()))
        {
            return Err(DifficultyError::Assessment("invalid vocabulary sense selection"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyDifficultyMethodology {
    pub framework: DifficultyFramework,
    pub levels: Vec<DifficultyLevel>,
    pub definition: DifficultyMetrics,
    pub calibration: DifficultyCalibration,
}

impl VocabularyDifficultyMethodology {
    pub fn validate(&self) -> Result<(), DifficultyError> {
        self.framework.validate(&self.levels)?;
        self.definition.validate()?;
        if self.definition.entity_type != DifficultyEntity::Vocabulary {
            return Err(DifficultyError::Entity);
        }
        if self.calibration.status != "illustrative_not_validated" || self.calibration.examples.is_empty() {
            return Err(DifficultyError::Calibration);
        }
        for example in &self.calibration.examples {
            if example.entity_type != DifficultyEntity::Vocabulary
                || !nonempty(&example.display) || !nonempty(&example.meaning) || !nonempty(&example.rationale)
                || example.scores.len() != self.definition.metrics.len()
            {
                return Err(DifficultyError::Calibration);
            }
            self.definition.score(&example.scores)?;
        }
        Ok(())
    }

    pub fn assessment_score(&self, assessment: &DifficultyAssessment) -> Result<DifficultyScore, DifficultyError> {
        validate_assessment(&self.framework, &self.definition, assessment)
    }
}

impl DifficultyDataset {
    pub fn vocabulary_methodology(&self) -> Result<VocabularyDifficultyMethodology, DifficultyError> {
        let methodology = VocabularyDifficultyMethodology {
            framework: self.framework.clone(),
            levels: self.levels.clone(),
            definition: self.definition(DifficultyEntity::Vocabulary)?.clone(),
            calibration: DifficultyCalibration {
                status: self.calibration.status.clone(),
                examples: self.calibration.examples.iter().filter(|example| example.entity_type == DifficultyEntity::Vocabulary).cloned().collect(),
            },
        };
        methodology.validate()?;
        Ok(methodology)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyDifficultyContext {
    pub methodology: VocabularyDifficultyMethodology,
    pub input: VocabularyDifficultyInput,
}

impl VocabularyDifficultyContext {
    pub fn fingerprint_input(&self) -> (&'static str, &Self) {
        (VOCABULARY_DIFFICULTY_CONTRACT, self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyMetricDraft {
    pub score: Option<u8>,
    pub rationale: String,
}

pub type DifficultyMetricDrafts = BTreeMap<String, DifficultyMetricDraft>;

pub fn validate_subjective_drafts(
    metrics: &[&DifficultyMetric],
    drafts: &DifficultyMetricDrafts,
) -> Result<(), DifficultyError> {
    for id in drafts.keys() {
        if !metrics.iter().any(|metric| metric.id == *id) {
            return Err(DifficultyError::Value(id.clone()));
        }
    }
    for metric in metrics {
        if metric.assessment_method != AssessmentMethod::EditorialOrAi
            || drafts.get(&metric.id).is_none_or(|draft| {
                draft.score.is_some_and(|score| !(1..=10).contains(&score))
                    || draft.rationale.trim().is_empty() || draft.rationale.chars().count() > 400
            })
        {
            return Err(DifficultyError::Value(metric.id.clone()));
        }
    }
    Ok(())
}

pub fn vocabulary_assessment(
    methodology: &VocabularyDifficultyMethodology,
    target: DifficultyTarget,
    drafts: DifficultyMetricDrafts,
    provenance: ModelProvenance,
    input_sha256: String,
    proposal_sha256: String,
) -> Result<DifficultyAssessment, DifficultyError> {
    methodology.validate()?;
    let subjective = methodology.definition.metrics.iter().filter(|metric| metric.assessment_method == AssessmentMethod::EditorialOrAi).collect::<Vec<_>>();
    validate_subjective_drafts(&subjective, &drafts)?;
    let mut scores = BTreeMap::new();
    let mut rationale = BTreeMap::new();
    for metric in &methodology.definition.metrics {
        let draft = drafts.get(&metric.id);
        scores.insert(metric.id.clone(), draft.and_then(|draft| draft.score));
        if let Some(draft) = draft {
            rationale.insert(metric.id.clone(), draft.rationale.clone());
        }
    }
    let assessment = DifficultyAssessment {
        target,
        framework_id: methodology.framework.id.clone(),
        version: methodology.framework.version,
        scores,
        rationale,
        origin: DifficultyAssessmentOrigin::AiAssisted,
        model_provenance: Some(provenance),
        proposal_sha256: Some(proposal_sha256),
        input_sha256: Some(input_sha256),
        editorial_note: "AI-assisted vocabulary assessment; objective frequency unavailable.".into(),
        review_status: ReviewStatus::Pending,
    };
    methodology.assessment_score(&assessment)?;
    Ok(assessment)
}
