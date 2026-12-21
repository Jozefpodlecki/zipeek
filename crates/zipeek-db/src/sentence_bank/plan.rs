use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_core::material::*;

use super::model::*;
use super::query::*;
use super::sql;

const MAX_SETS: usize = 250;
const INSERT_BATCH: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SentenceBankMutation {
    InsertSentence {
        sentence: Box<NewSentence>,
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
        set: NewSentenceSet,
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
    pub expected: SentenceBankResponse,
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
    pub fn validate_registry(&self, profile: &DictionaryWritingProfile) -> Result<(), SentenceBankError> {
        if let Some((draft, assessment)) = self.content() {
            profile.validate_draft(draft).map_err(invalid_debug)?;
            if let Some(assessment) = assessment {
                profile.validate_assessment(draft, assessment).map_err(SentenceBankError::Invalid)?;
            }
        }
        Ok(())
    }

    pub fn content(&self) -> Option<(&SentenceDraft, Option<&LinguisticAssessment>)> {
        match self {
            Self::InsertSentence { sentence, .. } => Some((&sentence.draft, sentence.assessment.as_ref())),
            Self::ReplaceSentence { sentence, .. } => Some((&sentence.draft, sentence.assessment.as_ref())),
            _ => None,
        }
    }

    pub(crate) fn allocation(&self) -> Option<Statement> {
        let sequence = match self {
            Self::InsertSentence { .. } => "sentence_ids",
            Self::CreateSet { .. } => "sentence_set_ids",
            _ => return None,
        };
        Some(Statement::new(
            format!("SELECT CAST(nextval('{sequence}') AS VARCHAR) AS id"),
            Vec::new(),
        ))
    }

    pub(crate) fn plan(&self, allocated: Option<&str>) -> Result<MutationPlan, SentenceBankError> {
        let mut guards = Vec::new();
        let mut writes = Vec::new();
        let mut postconditions = Vec::new();
        let (readback, expected) = match self {
            Self::InsertSentence { sentence, add_to } => {
                let sentence =
                    sentence.persisted(sentence_id(allocated.ok_or(SentenceBankError::ReadBack)?)?);
                let material = sentence.material()?;
                require_initial(material.revision())?;
                guards.push(Guard::new(
                    sql::SENTENCE_AVAILABLE,
                    vec![json!(sentence.id)],
                    "Sentence already exists",
                ));
                guard_forms(&mut guards, &sentence, None);
                writes.push(Statement::new(
                    sql::INSERT_SENTENCE,
                    vec![
                        json!(sentence.id),
                        json!(sentence.revision),
                        json!(sentence.draft.primary_form().language_code()),
                        json!(sentence.draft.intended_meaning()),
                        json!(origin_key(sentence.origin)),
                    ],
                ));
                write_forms(&mut writes, &sentence);
                write_analysis(&mut writes, &sentence)?;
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
                    SentenceBankResponse::Sentences(vec![sentence.clone()]),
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
                guard_forms(&mut guards, sentence, Some(&sentence.id));
                writes.push(Statement::new(
                    sql::UPDATE_SENTENCE,
                    vec![
                        json!(sentence.revision),
                        json!(sentence.draft.primary_form().language_code()),
                        json!(sentence.draft.intended_meaning()),
                        json!(sentence.id),
                    ],
                ));
                delete_analysis(&mut writes, &sentence.id);
                writes.push(Statement::new(sql::DELETE_FORMS, vec![json!(sentence.id)]));
                write_forms(&mut writes, sentence);
                write_analysis(&mut writes, sentence)?;
                (
                    SentenceBankQuery::GetSentence {
                        id: sentence.id.clone(),
                    },
                    SentenceBankResponse::Sentences(vec![sentence.as_ref().clone()]),
                )
            }
            Self::CreateSet { set } => {
                let set = set.persisted(set_id(allocated.ok_or(SentenceBankError::ReadBack)?)?);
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
                write_members(&mut writes, &set);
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
                writes.push(Statement::new(sql::DELETE_FORMS, vec![json!(id)]));
                writes.push(Statement::new(sql::DELETE_SENTENCE, vec![json!(id)]));
                for sql in [
                    sql::NO_SENTENCE_FORMS,
                    sql::NO_SENTENCE_MEMBERS,
                    sql::NO_SENTENCE_ANALYSIS,
                    sql::NO_SENTENCE_VOCABULARY,
                    sql::NO_SENTENCE_GRAMMAR,
                    sql::NO_SENTENCE_ANNOTATIONS,
                    sql::NO_SENTENCE_PRONUNCIATIONS,
                    sql::NO_SENTENCE_TRANSLATIONS,
                    sql::NO_SENTENCE_PROFICIENCY,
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
        let placeholders = vec!["CAST(? AS BIGINT)"; batch.len()].join(", ");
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
        sql::DELETE_ANNOTATIONS,
        sql::DELETE_PRONUNCIATIONS,
        sql::DELETE_TRANSLATIONS,
        sql::DELETE_PROFICIENCY,
        sql::DELETE_ANALYSIS,
    ] {
        writes.push(Statement::new(sql, vec![json!(id)]));
    }
}

fn guard_forms(guards: &mut Vec<Guard>, sentence: &SentenceRecord, replacing: Option<&str>) {
    for form in sentence.draft.forms() {
        guards.push(Guard::new(
            sql::FORM_AVAILABLE,
            vec![
                json!(form.language_code()),
                json!(form.orthography_code()),
                json!(form.normalized_text()),
                json!(replacing),
            ],
            "Another sentence already owns this written form",
        ));
    }
}

fn write_forms(writes: &mut Vec<Statement>, sentence: &SentenceRecord) {
    let rows = sentence
        .draft
        .forms()
        .iter()
        .enumerate()
        .map(|(position, form)| {
            vec![
                json!(sentence.id),
                json!(position),
                json!(form.language_code()),
                json!(form.orthography_code()),
                json!(form.text()),
                json!(form.normalized_text()),
            ]
        })
        .collect();
    batch_insert(writes, sql::INSERT_FORMS_PREFIX, 6, rows);
}

fn write_analysis(
    writes: &mut Vec<Statement>,
    sentence: &SentenceRecord,
) -> Result<(), SentenceBankError> {
    let Some(assessment) = &sentence.assessment else {
        return Ok(());
    };
    let a = &assessment.analysis;
    writes.push(Statement::new(sql::INSERT_ANALYSIS, vec![
        json!(sentence.id), json!(assessment.sentence_revision.get().to_string()), json!(assessment.acceptability.map(acceptability_key)),
        json!(assessment.explanation.text), json!(assessment.explanation.language_code), json!(assessment.methodology),
        json!(assessment.provenance.as_ref().map(|item| &item.provider)), json!(assessment.provenance.as_ref().map(|item| &item.model)), json!(a.rationale),
    ]));
    let pronunciations = a.pronunciations.iter().enumerate().map(|(position, item)| vec![json!(sentence.id), json!(position), json!(item.form_position), json!(item.transcription.notation_code), json!(item.transcription.variety_code), json!(item.transcription.text)]).collect();
    batch_insert(writes, sql::INSERT_PRONUNCIATIONS_PREFIX, 6, pronunciations);
    let translations = a.translations.iter().enumerate().map(|(position, item)| vec![json!(sentence.id), json!(position), json!(item.language_code), json!(item.kind.code()), json!(item.text)]).collect();
    batch_insert(writes, sql::INSERT_TRANSLATIONS_PREFIX, 5, translations);
    let proficiency = a.proficiency.iter().enumerate().map(|(position, item)| vec![json!(sentence.id), json!(position), json!(item.framework_code), json!(item.level_code)]).collect();
    batch_insert(writes, sql::INSERT_PROFICIENCY_PREFIX, 4, proficiency);
    for (kind, values) in [
        ("alternative", &a.alternatives),
        ("feature", &a.features),
        ("nuance", &a.nuance),
        ("note", &a.notes),
    ] {
        let rows = values
            .iter()
            .enumerate()
            .map(|(position, text)| {
                vec![
                    json!(sentence.id),
                    json!(kind),
                    json!(position),
                    json!(text),
                ]
            })
            .collect();
        batch_insert(writes, sql::INSERT_ANNOTATIONS_PREFIX, 4, rows);
    }
    let vocabulary = a.vocabulary.iter().enumerate().map(|(position, word)| vec![
        json!(sentence.id), json!(position), json!(word.form_position), json!(word.span.start()), json!(word.span.end()), json!(word.surface_text),
        json!(word.pronunciation.as_ref().map(|item| &item.text)), json!(word.pronunciation.as_ref().map(|item| &item.notation_code)), json!(word.pronunciation.as_ref().and_then(|item| item.variety_code.as_ref())),
        json!(word.meaning.as_ref().map(|item| &item.text)), json!(word.meaning.as_ref().map(|item| &item.language_code)),
        json!(word.lexical_reference.as_ref().map(|item| item.target.entry_id)), json!(word.lexical_reference.as_ref().and_then(|item| item.target.sense_id)), json!(word.lexical_reference.as_ref().map(|item| &item.dictionary_sha256)),
    ]).collect();
    batch_insert(writes, sql::INSERT_VOCABULARY_PREFIX, 14, vocabulary);
    let grammar = a.grammar.iter().enumerate().map(|(position, item)| vec![json!(sentence.id), json!(position), json!(item.form_position), json!(item.span.start()), json!(item.span.end()), json!(item.pattern), json!(item.explanation.text), json!(item.explanation.language_code), json!(item.example_fragment)]).collect();
    batch_insert(writes, sql::INSERT_GRAMMAR_PREFIX, 9, grammar);
    Ok(())
}

fn batch_insert(writes: &mut Vec<Statement>, prefix: &str, width: usize, rows: Vec<Vec<Value>>) {
    let placeholders = (0..width)
        .map(|index| {
            if index == 0 || (prefix == sql::INSERT_MEMBERS_PREFIX && index == 1) {
                "CAST(? AS BIGINT)"
            } else {
                "?"
            }
        })
        .collect::<Vec<_>>();
    let tuple = format!("({})", placeholders.join(", "));
    for batch in rows.chunks(INSERT_BATCH) {
        let sql = format!("{prefix}{}", vec![tuple.as_str(); batch.len()].join(", "));
        let parameters = batch.iter().flatten().cloned().collect();
        writes.push(Statement::new(sql, parameters));
    }
}

pub(crate) fn allocated_id(rows: &[Value]) -> Result<String, SentenceBankError> {
    match rows {
        [row] => row
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(SentenceBankError::ReadBack),
        _ => Err(SentenceBankError::ReadBack),
    }
}
