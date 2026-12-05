use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_core::material::{Acceptability, SentenceAnalysis, SentenceDraft, SentenceOrigin};

use super::model::{invalid_debug, sentence_id, sentence_key, set_id};
use super::sql::{SENTENCES, SETS};
use super::{SentenceBankError, SentenceRecord, SentenceSetRecord, Statement};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SentenceBankQuery {
    GetSentence {
        id: String,
    },
    FindSentence {
        hanzi: String,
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
                    "WHERE s.id = ?",
                    vec![json!(id)],
                    QueryKind::Sentences,
                )
            }
            Self::FindSentence { hanzi } => {
                let draft = SentenceDraft::new(hanzi, None).map_err(invalid_debug)?;
                (
                    SENTENCES,
                    "WHERE s.normalized_hanzi = ?",
                    vec![json!(sentence_key(draft.hanzi()))],
                    QueryKind::Sentences,
                )
            }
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
                    "WHERE contains(lower(s.hanzi || ' ' || coalesce(a.pinyin, '') || ' ' || coalesce(a.translation, '')), lower(?)) ORDER BY s.created_at DESC, s.id LIMIT ? OFFSET ?",
                    vec![json!(search.trim()), json!(limit), json!(offset)],
                    QueryKind::Sentences,
                )
            }
            Self::ListSetSentences { id, offset, limit } => {
                set_id(id)?;
                check_limit(*limit)?;
                (
                    SENTENCES,
                    "JOIN sentence_set_members m ON m.sentence_id = s.id WHERE m.set_id = ? ORDER BY m.position LIMIT ? OFFSET ?",
                    vec![json!(id), json!(limit), json!(offset)],
                    QueryKind::Sentences,
                )
            }
            Self::PracticeSentences { set_id: Some(id) } => {
                set_id(id)?;
                (
                    SENTENCES,
                    "JOIN sentence_set_members m ON m.sentence_id = s.id WHERE m.set_id = ? ORDER BY m.position LIMIT 1001",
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
                (SETS, "WHERE t.id = ?", vec![json!(id)], QueryKind::Sets)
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
struct SentenceRow {
    id: String,
    revision: String,
    origin: SentenceOrigin,
    hanzi: String,
    normalized_hanzi: String,
    intended_meaning: Option<String>,
    analysis_revision: String,
    schema_version: String,
    acceptability: Acceptability,
    explanation: String,
    pinyin: String,
    translation: String,
    difficulty: String,
    estimated_hsk: Option<String>,
    rationale: String,
    alternatives_json: String,
    features_json: String,
    nuance_json: String,
    notes_json: String,
    vocabulary_json: String,
    grammar_json: String,
}

impl SentenceRow {
    fn record(self) -> Result<SentenceRecord, SentenceBankError> {
        if self.revision != self.analysis_revision
            || self.schema_version != "1"
            || self.normalized_hanzi != sentence_key(&self.hanzi)
        {
            return Err(SentenceBankError::Invalid(
                "Invalid sentence key or stale/unsupported analysis".into(),
            ));
        }
        let estimated_hsk = self
            .estimated_hsk
            .as_deref()
            .map(str::parse::<u8>)
            .transpose()
            .map_err(invalid_debug)?;
        let record = SentenceRecord {
            id: self.id,
            revision: self.revision,
            origin: self.origin,
            hanzi: self.hanzi,
            intended_meaning: self.intended_meaning,
            acceptability: self.acceptability,
            explanation: self.explanation,
            pinyin: self.pinyin,
            analysis: SentenceAnalysis {
                translation: self.translation,
                alternatives: serde_json::from_str(&self.alternatives_json)?,
                features: serde_json::from_str(&self.features_json)?,
                nuance: serde_json::from_str(&self.nuance_json)?,
                difficulty: self.difficulty,
                estimated_hsk,
                rationale: self.rationale,
                vocabulary: serde_json::from_str(&self.vocabulary_json)?,
                grammar: serde_json::from_str(&self.grammar_json)?,
                notes: serde_json::from_str(&self.notes_json)?,
            },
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
