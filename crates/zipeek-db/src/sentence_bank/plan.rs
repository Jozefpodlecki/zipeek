use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_core::material::{Revision, SentenceSet};

use super::model::{acceptability_key, origin_key, revision, sentence_id, sentence_key, set_id};
use super::sql;
use super::{
    QueryPlan, SentenceBankError, SentenceBankQuery, SentenceBankResponse, SentenceRecord,
    SentenceSetRecord, SetTarget,
};

const MAX_SETS: usize = 250;
const INSERT_BATCH: usize = 128;

/// Only typed requests cross the service boundary. SQL and preconditions are built locally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SentenceBankMutation {
    InsertSentence {
        sentence: Box<SentenceRecord>,
        add_to: Option<SetTarget>,
    },
    AttachSentence {
        sentence: Box<SentenceRecord>,
        target: SetTarget,
    },
    ReplaceSentence {
        sentence: Box<SentenceRecord>,
        expected_revision: String,
    },
    CreateSet {
        set: SentenceSetRecord,
    },
    ReplaceSet {
        set: SentenceSetRecord,
        expected_revision: String,
    },
    DeleteSentence {
        id: String,
        expected_revision: String,
    },
    DeleteSet {
        id: String,
        expected_revision: String,
    },
}

pub(crate) struct Statement {
    pub sql: String,
    pub parameters: Vec<Value>,
}

impl Statement {
    pub fn new(sql: impl Into<String>, parameters: Vec<Value>) -> Self {
        Self {
            sql: sql.into(),
            parameters,
        }
    }
}

pub(crate) struct Guard {
    pub statement: Statement,
    error: &'static str,
}

impl Guard {
    fn new(sql: impl Into<String>, parameters: Vec<Value>, error: &'static str) -> Self {
        Self {
            statement: Statement::new(sql, parameters),
            error,
        }
    }

    pub(crate) fn check(&self, rows: &[Value]) -> Result<(), SentenceBankError> {
        match rows {
            [row] if row.get("ok").and_then(Value::as_bool) == Some(true) => Ok(()),
            [row] if row.get("ok").and_then(Value::as_bool) == Some(false) => {
                Err(SentenceBankError::Conflict(self.error))
            }
            _ => Err(SentenceBankError::ReadBack),
        }
    }
}

pub(crate) struct MutationPlan {
    pub guards: Vec<Guard>,
    pub writes: Vec<Statement>,
    pub postconditions: Vec<Guard>,
    pub readback: QueryPlan,
    expected: SentenceBankResponse,
}

impl MutationPlan {
    pub(crate) fn verify(&self, rows: Vec<Value>) -> Result<(), SentenceBankError> {
        if self.readback.decode(rows)? != self.expected {
            return Err(SentenceBankError::ReadBack);
        }
        Ok(())
    }
}

impl SentenceBankMutation {
    pub(crate) fn plan(&self) -> Result<MutationPlan, SentenceBankError> {
        let mut guards = Vec::new();
        let mut writes = Vec::new();
        let mut postconditions = Vec::new();
        let (readback, expected) = match self {
            Self::InsertSentence { sentence, add_to } => {
                let material = sentence.material()?;
                require_initial(material.revision())?;
                guards.push(Guard::new(
                    sql::SENTENCE_AVAILABLE,
                    vec![json!(sentence.id), json!(sentence_key(&sentence.hanzi))],
                    "Sentence already exists",
                ));
                writes.push(Statement::new(
                    sql::INSERT_SENTENCE,
                    vec![
                        json!(sentence.id),
                        json!(sentence.revision),
                        json!(sentence.hanzi),
                        json!(sentence_key(&sentence.hanzi)),
                        json!(sentence.intended_meaning),
                        json!(origin_key(sentence.origin)),
                    ],
                ));
                write_analysis(&mut writes, sentence)?;
                if let Some(target) = add_to {
                    append_member(
                        &mut guards,
                        &mut writes,
                        &mut postconditions,
                        &sentence.id,
                        target,
                    )?;
                }
                (
                    SentenceBankQuery::GetSentence {
                        id: sentence.id.clone(),
                    },
                    SentenceBankResponse::Sentences(vec![sentence.as_ref().clone()]),
                )
            }
            Self::AttachSentence { sentence, target } => {
                sentence.material()?;
                guards.push(sentence_revision_guard(&sentence.id, &sentence.revision));
                append_member(
                    &mut guards,
                    &mut writes,
                    &mut postconditions,
                    &sentence.id,
                    target,
                )?;
                (
                    SentenceBankQuery::GetSentence {
                        id: sentence.id.clone(),
                    },
                    SentenceBankResponse::Sentences(vec![sentence.as_ref().clone()]),
                )
            }
            Self::ReplaceSentence {
                sentence,
                expected_revision,
            } => {
                let material = sentence.material()?;
                require_next(material.revision(), expected_revision)?;
                guards.push(sentence_revision_guard(&sentence.id, expected_revision));
                guards.push(Guard::new(
                    sql::SENTENCE_ORIGIN_MATCHES,
                    vec![json!(sentence.id), json!(origin_key(sentence.origin))],
                    "Original sentence provenance cannot change",
                ));
                guards.push(Guard::new(
                    sql::SENTENCE_TEXT_AVAILABLE,
                    vec![json!(sentence_key(&sentence.hanzi)), json!(sentence.id)],
                    "Another sentence already has this text",
                ));
                writes.push(Statement::new(
                    sql::UPDATE_SENTENCE,
                    vec![
                        json!(sentence.revision),
                        json!(sentence.hanzi),
                        json!(sentence_key(&sentence.hanzi)),
                        json!(sentence.intended_meaning),
                        json!(sentence.id),
                    ],
                ));
                delete_analysis(&mut writes, &sentence.id);
                write_analysis(&mut writes, sentence)?;
                (
                    SentenceBankQuery::GetSentence {
                        id: sentence.id.clone(),
                    },
                    SentenceBankResponse::Sentences(vec![sentence.as_ref().clone()]),
                )
            }
            Self::CreateSet { set } => {
                let collection = set.collection()?;
                require_initial(collection.revision())?;
                guards.push(Guard::new(
                    sql::BANK_HAS_SET_CAPACITY,
                    vec![json!(MAX_SETS)],
                    "Too many Sentence Sets",
                ));
                guards.push(Guard::new(
                    sql::SET_AVAILABLE,
                    vec![json!(set.id), json!(set.name)],
                    "Sentence Set already exists",
                ));
                guard_members(&mut guards, &set.members);
                writes.push(Statement::new(
                    sql::INSERT_SET,
                    vec![json!(set.id), json!(set.revision), json!(set.name)],
                ));
                write_members(&mut writes, set);
                (
                    SentenceBankQuery::GetSet { id: set.id.clone() },
                    SentenceBankResponse::Sets(vec![set.clone()]),
                )
            }
            Self::ReplaceSet {
                set,
                expected_revision,
            } => {
                let collection = set.collection()?;
                require_next(collection.revision(), expected_revision)?;
                guards.push(set_revision_guard(&set.id, expected_revision));
                guards.push(Guard::new(
                    sql::SET_NAME_AVAILABLE,
                    vec![json!(set.name), json!(set.id)],
                    "Another Sentence Set has this name",
                ));
                guard_members(&mut guards, &set.members);
                writes.push(Statement::new(
                    sql::UPDATE_SET,
                    vec![json!(set.revision), json!(set.name), json!(set.id)],
                ));
                writes.push(Statement::new(sql::DELETE_SET_MEMBERS, vec![json!(set.id)]));
                write_members(&mut writes, set);
                (
                    SentenceBankQuery::GetSet { id: set.id.clone() },
                    SentenceBankResponse::Sets(vec![set.clone()]),
                )
            }
            Self::DeleteSentence {
                id,
                expected_revision,
            } => {
                sentence_id(id)?;
                revision(expected_revision)?;
                guards.push(sentence_revision_guard(id, expected_revision));
                writes.push(Statement::new(
                    sql::ADVANCE_CONTAINING_SETS,
                    vec![json!(id)],
                ));
                writes.push(Statement::new(
                    sql::DELETE_SENTENCE_MEMBERS,
                    vec![json!(id)],
                ));
                delete_analysis(&mut writes, id);
                writes.push(Statement::new(sql::DELETE_SENTENCE, vec![json!(id)]));
                for sql in [
                    sql::NO_SENTENCE_MEMBERS,
                    sql::NO_SENTENCE_ANALYSIS,
                    sql::NO_SENTENCE_VOCABULARY,
                    sql::NO_SENTENCE_GRAMMAR,
                ] {
                    postconditions.push(Guard::new(
                        sql,
                        vec![json!(id)],
                        "Sentence deletion left related rows",
                    ));
                }
                (
                    SentenceBankQuery::GetSentence { id: id.clone() },
                    SentenceBankResponse::Sentences(Vec::new()),
                )
            }
            Self::DeleteSet {
                id,
                expected_revision,
            } => {
                set_id(id)?;
                revision(expected_revision)?;
                guards.push(set_revision_guard(id, expected_revision));
                writes.push(Statement::new(sql::DELETE_SET_MEMBERS, vec![json!(id)]));
                writes.push(Statement::new(sql::DELETE_SET, vec![json!(id)]));
                postconditions.push(Guard::new(
                    sql::NO_SET_MEMBERS,
                    vec![json!(id)],
                    "Sentence Set deletion left membership rows",
                ));
                (
                    SentenceBankQuery::GetSet { id: id.clone() },
                    SentenceBankResponse::Sets(Vec::new()),
                )
            }
        };
        Ok(MutationPlan {
            guards,
            writes,
            postconditions,
            readback: readback.plan()?,
            expected,
        })
    }
}

fn require_initial(value: Revision) -> Result<(), SentenceBankError> {
    if value != Revision::INITIAL {
        return Err(SentenceBankError::Invalid(
            "New records require initial revision".into(),
        ));
    }
    Ok(())
}

fn next_revision(value: Revision) -> Result<Revision, SentenceBankError> {
    value
        .next()
        .ok_or_else(|| SentenceBankError::Invalid("Revision exhausted".into()))
}

fn require_next(value: Revision, expected: &str) -> Result<(), SentenceBankError> {
    if value != next_revision(revision(expected)?)? {
        return Err(SentenceBankError::Invalid(
            "Replacement requires exactly the next revision".into(),
        ));
    }
    Ok(())
}

fn sentence_revision_guard(id: &str, revision: &str) -> Guard {
    Guard::new(
        sql::SENTENCE_AT_REVISION,
        vec![json!(id), json!(revision)],
        "Sentence was changed or removed",
    )
}

fn set_revision_guard(id: &str, revision: &str) -> Guard {
    Guard::new(
        sql::SET_AT_REVISION,
        vec![json!(id), json!(revision)],
        "Sentence Set was changed or removed",
    )
}

fn append_member(
    guards: &mut Vec<Guard>,
    writes: &mut Vec<Statement>,
    postconditions: &mut Vec<Guard>,
    sentence: &str,
    target: &SetTarget,
) -> Result<(), SentenceBankError> {
    set_id(&target.id)?;
    let current = revision(&target.expected_revision)?;
    let next = next_revision(current)?;
    guards.push(set_revision_guard(&target.id, &target.expected_revision));
    guards.push(Guard::new(
        sql::SET_HAS_CAPACITY,
        vec![json!(target.id), json!(SentenceSet::MAX_MEMBERS)],
        "Sentence Set is full",
    ));
    guards.push(Guard::new(
        sql::MEMBERSHIP_AVAILABLE,
        vec![json!(target.id), json!(sentence)],
        "Sentence already belongs to the set",
    ));
    writes.push(Statement::new(
        sql::APPEND_MEMBER,
        vec![json!(target.id), json!(sentence), json!(target.id)],
    ));
    writes.push(Statement::new(
        sql::ADVANCE_SET_REVISION,
        vec![json!(next.get().to_string()), json!(target.id)],
    ));
    postconditions.push(Guard::new(
        sql::MEMBERSHIP_AT_REVISION,
        vec![
            json!(target.id),
            json!(sentence),
            json!(next.get().to_string()),
        ],
        "Sentence membership read-back failed",
    ));
    Ok(())
}

fn guard_members(guards: &mut Vec<Guard>, members: &[String]) {
    for batch in members.chunks(INSERT_BATCH) {
        let placeholders = vec!["?"; batch.len()].join(", ");
        let sql = format!(
            "SELECT (SELECT count(*) FROM sentences WHERE id IN ({placeholders})) = ? AS ok"
        );
        let mut params: Vec<_> = batch.iter().map(|id| json!(id)).collect();
        params.push(json!(batch.len()));
        guards.push(Guard::new(
            sql,
            params,
            "Sentence Set references a missing sentence",
        ));
    }
}

fn write_members(writes: &mut Vec<Statement>, set: &SentenceSetRecord) {
    let rows = set
        .members
        .iter()
        .enumerate()
        .map(|(position, id)| vec![json!(set.id), json!(id), json!(position)])
        .collect::<Vec<_>>();
    batch_insert(writes, sql::INSERT_MEMBERS_PREFIX, 3, rows);
}

fn delete_analysis(writes: &mut Vec<Statement>, id: &str) {
    for sql in [
        sql::DELETE_VOCABULARY,
        sql::DELETE_GRAMMAR,
        sql::DELETE_ANALYSIS,
    ] {
        writes.push(Statement::new(sql, vec![json!(id)]));
    }
}

fn write_analysis(
    writes: &mut Vec<Statement>,
    sentence: &SentenceRecord,
) -> Result<(), SentenceBankError> {
    let a = &sentence.analysis;
    writes.push(Statement::new(
        sql::INSERT_ANALYSIS,
        vec![
            json!(sentence.id),
            json!(sentence.revision),
            json!(acceptability_key(sentence.acceptability)),
            json!(sentence.explanation),
            json!(sentence.pinyin),
            json!(a.translation),
            json!(a.difficulty),
            json!(a.estimated_hsk),
            json!(a.rationale),
            json!(serde_json::to_string(&a.alternatives)?),
            json!(serde_json::to_string(&a.features)?),
            json!(serde_json::to_string(&a.nuance)?),
            json!(serde_json::to_string(&a.notes)?),
        ],
    ));
    let vocabulary = a
        .vocabulary
        .iter()
        .enumerate()
        .map(|(position, word)| {
            vec![
                json!(sentence.id),
                json!(position),
                json!(word.hanzi),
                json!(word.pinyin),
                json!(word.meaning),
            ]
        })
        .collect();
    batch_insert(writes, sql::INSERT_VOCABULARY_PREFIX, 5, vocabulary);
    let grammar = a
        .grammar
        .iter()
        .enumerate()
        .map(|(position, pattern)| {
            vec![
                json!(sentence.id),
                json!(position),
                json!(pattern.pattern),
                json!(pattern.explanation),
                json!(pattern.example_fragment),
            ]
        })
        .collect();
    batch_insert(writes, sql::INSERT_GRAMMAR_PREFIX, 5, grammar);
    Ok(())
}

fn batch_insert(writes: &mut Vec<Statement>, prefix: &str, width: usize, rows: Vec<Vec<Value>>) {
    let tuple = format!("({})", vec!["?"; width].join(", "));
    for batch in rows.chunks(INSERT_BATCH) {
        let sql = format!("{prefix}{}", vec![tuple.as_str(); batch.len()].join(", "));
        let parameters = batch.iter().flatten().cloned().collect();
        writes.push(Statement::new(sql, parameters));
    }
}
