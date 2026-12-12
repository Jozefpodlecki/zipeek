use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::{collections::BTreeSet, fmt, str::FromStr};
use thiserror::Error;
use zipeek_core::WordId;

use crate::learning::RecordingStatement;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct WordSetId(String);

impl WordSetId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for WordSetId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() == 32
            && value
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            Ok(Self(value.to_owned()))
        } else {
            Err("Invalid Word Set ID".to_owned())
        }
    }
}

impl TryFrom<String> for WordSetId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<WordSetId> for String {
    fn from(value: WordSetId) -> Self {
        value.0
    }
}

impl fmt::Display for WordSetId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

pub const MAX_SETS: usize = 250;
pub const MAX_WORDS: usize = 1000;
pub const MIN_PRACTICE_WORDS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserWordSet {
    pub id: WordSetId,
    pub name: String,
    pub word_ids: Vec<i32>,
}

pub fn valid_set_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

pub fn validate(sets: &[UserWordSet]) -> Result<(), String> {
    if sets.len() > MAX_SETS {
        return Err("Too many saved Word Sets".to_owned());
    }
    for (index, set) in sets.iter().enumerate() {
        if !valid_set_name(&set.name) {
            return Err(format!("Invalid name for Word Set {index}"));
        }
        if set.word_ids.len() > MAX_WORDS
            || set.word_ids.iter().any(|id| *id <= 0)
            || set.word_ids.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err(format!("Invalid IDs for Word Set {index}"));
        }
        if sets[..index].iter().any(|other| other.id == set.id) {
            return Err("Word Set IDs must be unique".to_owned());
        }
        if sets[..index].iter().any(|other| other.name == set.name) {
            return Err("Word Set names must be unique".to_owned());
        }
    }
    Ok(())
}

pub fn decode(raw: &str) -> Result<Vec<UserWordSet>, String> {
    let sets: Vec<UserWordSet> = serde_json::from_str(raw)
        .map_err(|error| format!("Invalid saved Word Set data: {error}"))?;
    validate(&sets)?;
    Ok(sets)
}

const MEMBER_CHECK_BATCH: usize = 512;

#[derive(Debug, Error)]
pub enum MemberCheckError {
    #[error("Word Set member {0} does not exist in the installed dictionary")]
    UnknownWord(WordId),
    #[error("Unexpected dictionary membership response")]
    UnexpectedResponse,
}

pub struct MemberCheck {
    ids: Vec<WordId>,
}

impl MemberCheck {
    pub fn statement(&self) -> RecordingStatement {
        RecordingStatement {
            sql: "SELECT id FROM lexical_entries WHERE id IN (SELECT CAST(unnest(string_split(CAST(? AS VARCHAR), ',')) AS INTEGER))",
            parameters: vec![serde_json::json!(
                self.ids
                    .iter()
                    .map(WordId::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            )],
        }
    }

    pub fn verify(&self, rows: Vec<DictionaryMemberRow>) -> Result<(), MemberCheckError> {
        let count = rows.len();
        let found = rows
            .into_iter()
            .map(|row| WordId::try_from(i64::from(row.id)))
            .collect::<Result<BTreeSet<_>, _>>()
            .map_err(|_| MemberCheckError::UnexpectedResponse)?;
        if let Some(id) = self.ids.iter().find(|id| !found.contains(id)) {
            return Err(MemberCheckError::UnknownWord(*id));
        }
        if count != self.ids.len() || found.len() != count {
            return Err(MemberCheckError::UnexpectedResponse);
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct DictionaryMemberRow {
    id: i32,
}

pub fn member_checks(sets: &[UserWordSet]) -> Result<Vec<MemberCheck>, String> {
    validate(sets)?;
    let ids = sets
        .iter()
        .flat_map(|set| set.word_ids.iter().copied())
        .map(|id| WordId::try_from(i64::from(id)))
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(|error| error.to_string())?
        .into_iter()
        .collect::<Vec<_>>();
    Ok(ids
        .chunks(MEMBER_CHECK_BATCH)
        .map(|ids| MemberCheck { ids: ids.to_vec() })
        .collect())
}

pub const READ_STATE: &str = "SELECT active FROM word_set_repository";
pub const READ_SETS: &str = "SELECT id, name, position FROM word_sets ORDER BY position LIMIT 251";
pub const READ_MEMBERS: &str =
    "SELECT set_id, word_id FROM word_set_members ORDER BY set_id, word_id LIMIT 250001";

#[derive(Debug, Deserialize)]
pub struct RepositoryState {
    pub active: bool,
}

#[derive(Debug, Deserialize)]
pub struct SetRow {
    pub id: WordSetId,
    pub name: String,
    pub position: u32,
}

#[derive(Debug, Deserialize)]
pub struct MemberRow {
    pub set_id: WordSetId,
    pub word_id: i32,
}

pub fn assemble(
    states: Vec<RepositoryState>,
    rows: Vec<SetRow>,
    members: Vec<MemberRow>,
) -> Result<Option<Vec<UserWordSet>>, String> {
    if states.is_empty() {
        return if rows.is_empty() && members.is_empty() {
            Ok(None)
        } else {
            Err("Word Set database has records without an active repository".into())
        };
    }
    if states.len() != 1
        || !states[0].active
        || rows.len() > MAX_SETS
        || members.len() > MAX_SETS * MAX_WORDS
    {
        return Err("Invalid Word Set database repository".into());
    }
    let mut by_id = HashMap::new();
    let mut sets = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        if row.position as usize != index || by_id.insert(row.id.clone(), index).is_some() {
            return Err("Invalid Word Set order or duplicate ID".into());
        }
        sets.push(UserWordSet {
            id: row.id,
            name: row.name,
            word_ids: Vec::new(),
        });
    }
    for member in members {
        let index = by_id.get(&member.set_id).ok_or("Orphan Word Set member")?;
        sets[*index].word_ids.push(member.word_id);
    }
    validate(&sets)?;
    Ok(Some(sets))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplaceWordSets {
    pub expected: Option<Vec<UserWordSet>>,
    pub replacement: Option<Vec<UserWordSet>>,
}

impl ReplaceWordSets {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(sets) = &self.expected {
            validate(sets)?;
        }
        if let Some(sets) = &self.replacement {
            validate(sets)?;
        }
        Ok(())
    }

    pub fn check_current(&self, current: &Option<Vec<UserWordSet>>) -> Result<(), String> {
        if &self.expected == current {
            Ok(())
        } else {
            Err("Word Sets changed in another operation; reload before retrying".into())
        }
    }

    pub fn statements(&self) -> Result<Vec<RecordingStatement>, String> {
        self.validate()?;
        let mut plan = [
            "DELETE FROM word_set_members",
            "DELETE FROM word_sets",
            "DELETE FROM word_set_repository",
        ]
        .into_iter()
        .map(|sql| RecordingStatement {
            sql,
            parameters: vec![],
        })
        .collect::<Vec<_>>();
        if let Some(sets) = &self.replacement {
            plan.push(RecordingStatement {
                sql: "INSERT INTO word_set_repository VALUES (true)",
                parameters: vec![],
            });
            for (position, set) in sets.iter().enumerate() {
                plan.push(RecordingStatement {
                    sql: "INSERT INTO word_sets (id, name, position) VALUES (?, ?, ?)",
                    parameters: vec![json!(set.id.as_str()), json!(set.name), json!(position)],
                });
                if !set.word_ids.is_empty() {
                    plan.push(RecordingStatement {
                        sql: "INSERT INTO word_set_members SELECT ?, CAST(unnest(string_split(CAST(? AS VARCHAR), ',')) AS INTEGER)",
                        parameters: vec![json!(set.id.as_str()), json!(set.word_ids.iter().map(i32::to_string).collect::<Vec<_>>().join(","))],
                    });
                }
            }
        }
        Ok(plan)
    }
}

#[cfg(test)]
mod repository_tests {
    use super::*;

    fn sample() -> UserWordSet {
        UserWordSet {
            id: "0123456789abcdef0123456789abcdef".parse().unwrap(),
            name: "Review".into(),
            word_ids: vec![1, 12],
        }
    }

    #[test]
    fn dictionary_checks_reject_missing_and_unexpected_members() {
        let mut checks = member_checks(&[sample()]).unwrap();
        let check = checks.pop().unwrap();
        assert!(checks.is_empty());
        assert!(
            check
                .verify(vec![
                    DictionaryMemberRow { id: 12 },
                    DictionaryMemberRow { id: 1 }
                ])
                .is_ok()
        );
        assert!(matches!(
            check.verify(vec![DictionaryMemberRow { id: 1 }]),
            Err(MemberCheckError::UnknownWord(_))
        ));
        assert!(matches!(
            check.verify(vec![
                DictionaryMemberRow { id: 1 },
                DictionaryMemberRow { id: 12 },
                DictionaryMemberRow { id: 12 }
            ]),
            Err(MemberCheckError::UnexpectedResponse)
        ));
        assert!(matches!(
            check.verify(vec![
                DictionaryMemberRow { id: 1 },
                DictionaryMemberRow { id: 12 },
                DictionaryMemberRow { id: 13 }
            ]),
            Err(MemberCheckError::UnexpectedResponse)
        ));
    }

    #[test]
    fn dictionary_checks_are_bounded_and_deduplicated() {
        let mut first = sample();
        first.word_ids = (1..=600).collect();
        let mut second = sample();
        second.id = "1123456789abcdef0123456789abcdef".parse().unwrap();
        second.name = "Other".into();
        let checks = member_checks(&[first, second]).unwrap();
        assert_eq!(checks.len(), 2);
        assert_eq!(checks[0].ids.len(), MEMBER_CHECK_BATCH);
        assert_eq!(checks[1].ids.len(), 600 - MEMBER_CHECK_BATCH);
        assert_eq!(checks[0].statement().parameters.len(), 1);
    }

    #[test]
    fn empty_active_repository_is_distinct_from_inactive() {
        assert_eq!(assemble(vec![], vec![], vec![]).unwrap(), None);
        assert_eq!(
            assemble(vec![RepositoryState { active: true }], vec![], vec![]).unwrap(),
            Some(vec![])
        );
    }

    #[test]
    fn normalized_rows_preserve_set_and_membership() {
        let expected = sample();
        let row = SetRow {
            id: expected.id.clone(),
            name: expected.name.clone(),
            position: 0,
        };
        let members = expected
            .word_ids
            .iter()
            .map(|id| MemberRow {
                set_id: expected.id.clone(),
                word_id: *id,
            })
            .collect();
        assert_eq!(
            assemble(vec![RepositoryState { active: true }], vec![row], members).unwrap(),
            Some(vec![expected])
        );
    }

    #[test]
    fn rejects_conflicting_snapshots_and_orphans() {
        let set = sample();
        let command = ReplaceWordSets {
            expected: None,
            replacement: Some(vec![set.clone()]),
        };
        assert!(command.check_current(&Some(vec![])).is_err());
        assert!(command.check_current(&None).is_ok());
        assert!(
            assemble(
                vec![RepositoryState { active: true }],
                vec![],
                vec![MemberRow {
                    set_id: set.id,
                    word_id: 1
                }]
            )
            .is_err()
        );
    }
}
