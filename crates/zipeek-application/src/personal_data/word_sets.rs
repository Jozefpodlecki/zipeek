use thiserror::Error;
use zipeek_core::WordId;
use zipeek_db::word_sets::{MAX_SETS, MAX_WORDS, UserWordSet, WordSetId, decode, valid_set_name, validate};

#[derive(Debug, Error)]
pub enum WordSetMutationError {
    #[error("Enter a unique name (1–64 characters)")]
    InvalidNewName,
    #[error("Enter a name (1–64 characters)")]
    InvalidName,
    #[error("Word Set names must be unique")]
    DuplicateName,
    #[error("Word Set IDs must be unique")]
    DuplicateId,
    #[error("Word Set limit reached")]
    SetLimit,
    #[error("Word Set not found")]
    NotFound,
    #[error("Imported Word Set ID has a conflicting name")]
    ImportIdConflict,
    #[error("Imported Word Set name belongs to a different ID")]
    ImportNameConflict,
    #[error("Word Set contains too many words")]
    MemberLimit,
    #[error("{0}")]
    InvalidData(String),
    #[error(transparent)]
    Encoding(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
#[error("Conflicting Word Set copies; both were preserved")]
pub struct WordSetSnapshotConflict;

pub enum WordSetSnapshots<'a> {
    Local(&'a [UserWordSet]),
    Database(&'a [UserWordSet]),
    Both { local: &'a [UserWordSet], database: &'a [UserWordSet] },
    Empty,
}

impl<'a> WordSetSnapshots<'a> {
    pub fn new(local: Option<&'a [UserWordSet]>, database: Option<&'a [UserWordSet]>) -> Self {
        match (local, database) {
            (Some(local), Some(database)) => Self::Both { local, database },
            (Some(local), None) => Self::Local(local),
            (None, Some(database)) => Self::Database(database),
            (None, None) => Self::Empty,
        }
    }

    pub fn resolve(self) -> Result<Vec<UserWordSet>, WordSetSnapshotConflict> {
        match self {
            Self::Both { local, database } if local != database => Err(WordSetSnapshotConflict),
            Self::Both { local, .. } | Self::Local(local) | Self::Database(local) => Ok(local.to_vec()),
            Self::Empty => Ok(Vec::new()),
        }
    }
}

pub fn find<'a>(sets: &'a [UserWordSet], id: &WordSetId) -> Option<&'a UserWordSet> {
    sets.iter().find(|set| &set.id == id)
}

fn find_mut<'a>(sets: &'a mut [UserWordSet], id: &WordSetId) -> Result<&'a mut UserWordSet, WordSetMutationError> {
    sets.iter_mut().find(|set| &set.id == id).ok_or(WordSetMutationError::NotFound)
}

pub fn create(sets: &mut Vec<UserWordSet>, id: WordSetId, name: &str) -> Result<(), WordSetMutationError> {
    let name = name.trim();
    if !valid_set_name(name) || sets.iter().any(|set| set.name == name) {
        return Err(WordSetMutationError::InvalidNewName);
    }
    if sets.len() >= MAX_SETS {
        return Err(WordSetMutationError::SetLimit);
    }
    if find(sets, &id).is_some() {
        return Err(WordSetMutationError::DuplicateId);
    }
    sets.push(UserWordSet { id, name: name.to_owned(), word_ids: Vec::new() });
    Ok(())
}

pub fn rename(sets: &mut [UserWordSet], id: &WordSetId, name: &str) -> Result<(), WordSetMutationError> {
    let name = name.trim();
    if !valid_set_name(name) {
        return Err(WordSetMutationError::InvalidName);
    }
    if sets.iter().any(|set| &set.id != id && set.name == name) {
        return Err(WordSetMutationError::DuplicateName);
    }
    find_mut(sets, id)?.name = name.to_owned();
    Ok(())
}

pub fn delete(sets: &mut Vec<UserWordSet>, id: &WordSetId) -> Result<(), WordSetMutationError> {
    let index = sets.iter().position(|set| &set.id == id).ok_or(WordSetMutationError::NotFound)?;
    sets.remove(index);
    Ok(())
}

pub fn export(sets: &[UserWordSet]) -> Result<String, WordSetMutationError> {
    validate(sets).map_err(WordSetMutationError::InvalidData)?;
    Ok(serde_json::to_string_pretty(sets)?)
}

pub fn merge_import(sets: &mut Vec<UserWordSet>, raw: &str) -> Result<usize, WordSetMutationError> {
    let incoming = decode(raw).map_err(WordSetMutationError::InvalidData)?;
    let mut merged = sets.clone();
    let mut added = 0;
    for new_set in incoming {
        if let Some(existing) = merged.iter_mut().find(|set| set.id == new_set.id) {
            if existing.name != new_set.name {
                return Err(WordSetMutationError::ImportIdConflict);
            }
            existing.word_ids.extend(new_set.word_ids);
            existing.word_ids.sort_unstable();
            existing.word_ids.dedup();
        } else if merged.iter().any(|set| set.name == new_set.name) {
            return Err(WordSetMutationError::ImportNameConflict);
        } else {
            merged.push(new_set);
            added += 1;
        }
    }
    validate(&merged).map_err(WordSetMutationError::InvalidData)?;
    *sets = merged;
    Ok(added)
}

pub fn set_membership(sets: &mut [UserWordSet], set_id: &WordSetId, id: WordId, included: bool) -> Result<(), WordSetMutationError> {
    let id = id.as_i32();
    let set = find_mut(sets, set_id)?;
    match (set.word_ids.binary_search(&id), included) {
        (Ok(position), false) => { set.word_ids.remove(position); }
        (Err(position), true) if set.word_ids.len() < MAX_WORDS => { set.word_ids.insert(position, id); }
        (Err(_), true) => return Err(WordSetMutationError::MemberLimit),
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{WordSetMutationError, WordSetSnapshots, create, export, merge_import, rename, set_membership};
    use zipeek_db::word_sets::WordSetId;
    use zipeek_core::WordId;

    fn word(value: i64) -> WordId {
        WordId::try_from(value).unwrap()
    }

    fn id(value: u8) -> WordSetId {
        format!("{value:032x}").parse().unwrap()
    }

    #[test]
    fn snapshot_resolution_preserves_conflicting_copies() {
        let mut local = Vec::new();
        create(&mut local, id(1), "Local").unwrap();
        let mut database = local.clone();
        assert!(WordSetSnapshots::new(None, None).resolve().unwrap().is_empty());
        assert_eq!(WordSetSnapshots::new(Some(&local), None).resolve().unwrap(), local);
        assert_eq!(WordSetSnapshots::new(None, Some(&database)).resolve().unwrap(), database);
        assert_eq!(WordSetSnapshots::new(Some(&local), Some(&database)).resolve().unwrap(), local);
        rename(&mut database, &id(1), "Database").unwrap();
        assert!(WordSetSnapshots::new(Some(&local), Some(&database)).resolve().is_err());
        assert_eq!(local[0].name, "Local");
        assert_eq!(database[0].name, "Database");
    }

    #[test]
    fn membership_is_sorted_and_idempotent() {
        let mut sets = Vec::new();
        create(&mut sets, id(1), " Review ").unwrap();
        for value in [3, 1, 3, 2] {
            set_membership(&mut sets, &id(1), word(value), true).unwrap();
        }
        assert_eq!(sets[0].name, "Review");
        assert_eq!(sets[0].word_ids, vec![1, 2, 3]);
        set_membership(&mut sets, &id(1), word(2), false).unwrap();
        assert_eq!(sets[0].word_ids, vec![1, 3]);
    }

    #[test]
    fn duplicate_names_and_ids_are_rejected_without_mutation() {
        let mut sets = Vec::new();
        create(&mut sets, id(1), "One").unwrap();
        create(&mut sets, id(2), "Two").unwrap();
        let previous = sets.clone();
        assert!(matches!(create(&mut sets, id(1), "Three"), Err(WordSetMutationError::DuplicateId)));
        assert!(matches!(rename(&mut sets, &id(2), "One"), Err(WordSetMutationError::DuplicateName)));
        assert_eq!(sets, previous);
    }

    #[test]
    fn import_merges_matching_identity_and_is_atomic_on_conflict() {
        let mut sets = Vec::new();
        create(&mut sets, id(1), "One").unwrap();
        set_membership(&mut sets, &id(1), word(1), true).unwrap();
        let mut incoming = sets.clone();
        set_membership(&mut incoming, &id(1), word(2), true).unwrap();
        assert_eq!(merge_import(&mut sets, &export(&incoming).unwrap()).unwrap(), 0);
        assert_eq!(sets[0].word_ids, vec![1, 2]);
        rename(&mut incoming, &id(1), "Conflicting").unwrap();
        let previous = sets.clone();
        assert!(matches!(merge_import(&mut sets, &export(&incoming).unwrap()), Err(WordSetMutationError::ImportIdConflict)));
        assert_eq!(sets, previous);
    }
}
