use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_core::material::*;

use super::Statement;
use super::model::*;
use super::sql::{SENTENCES, SETS};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SentenceBankQuery {
    GetSentence {
        id: String,
    },
    FindSentence {
        form: WrittenForm,
    },
    ListSentences {
        search: String,
        offset: u32,
        limit: u32,
    },
    ListSetSentences {
        id: String,
        offset: u32,
        limit: u32,
    },
    PracticeSentences {
        set_id: Option<String>,
    },
    GetSet {
        id: String,
    },
    ListSets,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "items", rename_all = "snake_case")]
pub enum SentenceBankResponse {
    Sentences(Vec<SentenceRecord>),
    Sets(Vec<SentenceSetRecord>),
}

#[derive(Clone, Copy)]
enum QueryKind {
    Sentences,
    Sets,
}

pub(crate) struct QueryPlan {
    pub statement: Statement,
    kind: QueryKind,
}

impl SentenceBankQuery {
    pub(crate) fn plan(&self) -> Result<QueryPlan, SentenceBankError> {
        let (base, suffix, parameters, kind) = match self {
            Self::GetSentence { id } => {
                sentence_id(id)?;
                (
                    SENTENCES,
                    "WHERE s.id = CAST(? AS BIGINT)",
                    vec![json!(id)],
                    QueryKind::Sentences,
                )
            }
            Self::FindSentence { form } => (
                SENTENCES,
                "WHERE EXISTS (SELECT 1 FROM sentence_forms matching WHERE matching.sentence_id = s.id AND matching.language_code = ? AND matching.orthography_code = ? AND matching.normalized_text = ?)",
                vec![
                    json!(form.language_code()),
                    json!(form.orthography_code()),
                    json!(form.normalized_text()),
                ],
                QueryKind::Sentences,
            ),
            Self::ListSentences {
                search,
                offset,
                limit,
            } => {
                if search.chars().count() > 500 || search.chars().any(char::is_control) {
                    return Err(SentenceBankError::Invalid("Invalid sentence search".into()));
                }
                check_limit(*limit)?;
                (
                    SENTENCES,
                    "WHERE EXISTS (SELECT 1 FROM sentence_forms matching WHERE matching.sentence_id = s.id AND contains(lower(matching.text || ' ' || coalesce(pronunciation.transcription, '') || ' ' || coalesce(translation.text, '')), lower(?))) ORDER BY s.created_at DESC, s.id LIMIT ? OFFSET ?",
                    vec![json!(search.trim()), json!(limit), json!(offset)],
                    QueryKind::Sentences,
                )
            }
            Self::ListSetSentences { id, offset, limit } => {
                set_id(id)?;
                check_limit(*limit)?;
                (
                    SENTENCES,
                    "JOIN sentence_set_members m ON m.sentence_id = s.id WHERE m.set_id = CAST(? AS BIGINT) ORDER BY m.position LIMIT ? OFFSET ?",
                    vec![json!(id), json!(limit), json!(offset)],
                    QueryKind::Sentences,
                )
            }
            Self::PracticeSentences { set_id: Some(id) } => {
                set_id(id)?;
                (
                    SENTENCES,
                    "JOIN sentence_set_members m ON m.sentence_id = s.id WHERE m.set_id = CAST(? AS BIGINT) ORDER BY m.position LIMIT 1001",
                    vec![json!(id)],
                    QueryKind::Sentences,
                )
            }
            Self::PracticeSentences { set_id: None } => (
                SENTENCES,
                "ORDER BY s.created_at DESC, s.id LIMIT 1001",
                Vec::new(),
                QueryKind::Sentences,
            ),
            Self::GetSet { id } => {
                set_id(id)?;
                (
                    SETS,
                    "WHERE t.id = CAST(? AS BIGINT)",
                    vec![json!(id)],
                    QueryKind::Sets,
                )
            }
            Self::ListSets => (
                SETS,
                "ORDER BY lower(t.name), t.id",
                Vec::new(),
                QueryKind::Sets,
            ),
        };
        Ok(QueryPlan {
            statement: Statement::new(format!("{base} {suffix}"), parameters),
            kind,
        })
    }
}

fn check_limit(limit: u32) -> Result<(), SentenceBankError> {
    if !(1..=100).contains(&limit) {
        return Err(SentenceBankError::Invalid(
            "Sentence page size must be 1–100".into(),
        ));
    }
    Ok(())
}

impl QueryPlan {
    pub(crate) fn decode(
        &self,
        rows: Vec<Value>,
    ) -> Result<SentenceBankResponse, SentenceBankError> {
        match self.kind {
            QueryKind::Sentences => {
                let records = rows
                    .into_iter()
                    .map(|row| {
                        let row: SentenceRow = serde_json::from_value(row)?;
                        row.record()
                    })
                    .collect::<Result<Vec<_>, SentenceBankError>>()?;
                Ok(SentenceBankResponse::Sentences(records))
            }
            QueryKind::Sets => {
                let records = rows
                    .into_iter()
                    .map(|row| {
                        let row: SetRow = serde_json::from_value(row)?;
                        row.record()
                    })
                    .collect::<Result<Vec<_>, SentenceBankError>>()?;
                Ok(SentenceBankResponse::Sets(records))
            }
        }
    }
}

#[derive(Deserialize)]
struct StoredForm {
    position: usize,
    language_code: LanguageCode,
    orthography_code: OrthographyCode,
    text: String,
    normalized_text: String,
}

#[derive(Deserialize)]
struct SentenceRow {
    id: String,
    language_code: LanguageCode,
    revision: String,
    origin: SentenceOrigin,
    intended_meaning: Option<String>,
    forms_json: String,
    analysis_revision: Option<String>,
    has_assessment_rows: bool,
    invalid_annotation_form: bool,
    acceptability: Option<Acceptability>,
    explanation: Option<String>,
    pinyin: Option<String>,
    translation: Option<String>,
    estimated_hsk: Option<String>,
    rationale: Option<String>,
    alternatives_json: String,
    features_json: String,
    nuance_json: String,
    notes_json: String,
    vocabulary_json: String,
    grammar_json: String,
}

impl SentenceRow {
    fn record(self) -> Result<SentenceRecord, SentenceBankError> {
        let stored: Vec<StoredForm> = serde_json::from_str(&self.forms_json)?;
        let forms = stored
            .into_iter()
            .enumerate()
            .map(|(position, row)| {
                let form = WrittenForm::new(row.language_code, row.orthography_code, row.text)
                    .map_err(invalid_debug)?;
                if row.position != position
                    || form.language_code() != &self.language_code
                    || form.normalized_text() != row.normalized_text
                {
                    return Err(SentenceBankError::Invalid(
                        "Invalid stored written form order, language or normalized key".into(),
                    ));
                }
                Ok(form)
            })
            .collect::<Result<Vec<_>, SentenceBankError>>()?;
        let draft =
            SentenceDraft::new(forms, self.intended_meaning.as_deref()).map_err(invalid_debug)?;
        let mandarin_assessment = match self.analysis_revision {
            Some(analysis_revision) => {
                if analysis_revision != self.revision || self.invalid_annotation_form {
                    return Err(SentenceBankError::Invalid(
                        "Stale or incorrectly owned assessment".into(),
                    ));
                }
                Some(MandarinSentenceAssessment {
                    acceptability: self.acceptability.ok_or(SentenceBankError::ReadBack)?,
                    explanation: self.explanation.ok_or(SentenceBankError::ReadBack)?,
                    pinyin: self.pinyin.ok_or(SentenceBankError::ReadBack)?,
                    analysis: SentenceAnalysis {
                        translation: self.translation.ok_or(SentenceBankError::ReadBack)?,
                        alternatives: serde_json::from_str(&self.alternatives_json)?,
                        features: serde_json::from_str(&self.features_json)?,
                        nuance: serde_json::from_str(&self.nuance_json)?,
                        estimated_hsk: self
                            .estimated_hsk
                            .as_deref()
                            .map(str::parse::<u8>)
                            .transpose()
                            .map_err(invalid_debug)?,
                        rationale: self.rationale.ok_or(SentenceBankError::ReadBack)?,
                        vocabulary: serde_json::from_str(&self.vocabulary_json)?,
                        grammar: serde_json::from_str(&self.grammar_json)?,
                        notes: serde_json::from_str(&self.notes_json)?,
                    },
                })
            }
            None => {
                if self.has_assessment_rows {
                    return Err(SentenceBankError::Invalid(
                        "Annotations without an owning assessment".into(),
                    ));
                }
                None
            }
        };
        let record = SentenceRecord {
            id: self.id,
            revision: self.revision,
            origin: self.origin,
            draft,
            mandarin_assessment,
        };
        record.material()?;
        Ok(record)
    }
}

#[derive(Deserialize)]
struct SetRow {
    id: String,
    revision: String,
    name: String,
    members_json: String,
    orphaned: bool,
}

impl SetRow {
    fn record(self) -> Result<SentenceSetRecord, SentenceBankError> {
        if self.orphaned {
            return Err(SentenceBankError::Invalid(
                "Sentence Set contains a missing sentence".into(),
            ));
        }
        let record = SentenceSetRecord {
            id: self.id,
            revision: self.revision,
            name: self.name,
            members: serde_json::from_str(&self.members_json)?,
        };
        record.collection()?;
        Ok(record)
    }
}
