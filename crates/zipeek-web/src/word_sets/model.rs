use std::collections::HashSet;

use web_sys::Storage;

pub use zipeek_db::word_sets::{CourseWordSetSource, UserWordSet, WordSetId, COURSE_WORD_SET_SIZE, MIN_PRACTICE_WORDS, decode};
use zipeek_db::word_sets::{MAX_SETS, MAX_WORDS, valid_course_source, valid_set_name, validate};

pub fn generate_id() -> Result<WordSetId, String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| format!("Cannot generate Word Set ID: {error}"))?;
    let id: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    id.parse()
}

pub fn find<'a>(sets: &'a [UserWordSet], id: &WordSetId) -> Option<&'a UserWordSet> {
    sets.iter().find(|set| &set.id == id)
}

fn find_mut<'a>(
    sets: &'a mut [UserWordSet],
    id: &WordSetId,
) -> Result<&'a mut UserWordSet, String> {
    sets.iter_mut()
        .find(|set| &set.id == id)
        .ok_or_else(|| "Word Set not found".to_owned())
}

pub(super) const KEY: &str = "zipeek.user_word_sets.v1";
const ACTIVE_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";

pub(super) fn active_dictionary_set(storage: &Storage) -> Option<WordSetId> {
    storage
        .get_item(ACTIVE_SET_KEY)
        .ok()
        .flatten()
        .and_then(|value| value.parse().ok())
}

pub(super) fn set_active_dictionary_set(storage: &Storage, id: Option<&WordSetId>) -> Result<(), String> {
    match id {
        Some(id) => storage.set_item(ACTIVE_SET_KEY, id.as_str()),
        None => storage.remove_item(ACTIVE_SET_KEY),
    }
    .map_err(|_| "Could not save the active Dictionary Word Set".to_owned())
}

pub(super) fn write(storage: &Storage, sets: &[UserWordSet]) -> Result<(), String> {
    validate(sets)?;
    let raw = serde_json::to_string(sets).map_err(|error| error.to_string())?;
    storage
        .set_item(KEY, &raw)
        .map_err(|_| "Could not save Word Sets".to_owned())
}

pub(super) fn create(sets: &mut Vec<UserWordSet>, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !valid_set_name(name) || sets.iter().any(|set| set.name == name) {
        return Err("Enter a unique name (1–64 characters)".to_owned());
    }
    if sets.len() >= MAX_SETS {
        return Err("Word Set limit reached".to_owned());
    }
    sets.push(UserWordSet {
        id: generate_id()?,
        name: name.to_owned(),
        word_ids: Vec::new(),
        source: None,
    });
    Ok(())
}

pub(super) fn create_with_words(
    sets: &mut Vec<UserWordSet>,
    name: &str,
    word_ids: &[i32],
) -> Result<(), String> {
    if word_ids.is_empty() || word_ids.len() > MAX_WORDS {
        return Err("Course vocabulary is empty or exceeds the Word Set limit".to_owned());
    }
    let mut sorted = word_ids.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != word_ids.len() || sorted.iter().any(|id| *id <= 0) {
        return Err("Course vocabulary contains invalid or repeated dictionary IDs".to_owned());
    }
    create(sets, name)?;
    if let Some(set) = sets.last_mut() {
        set.word_ids = sorted;
    }
    Ok(())
}

pub(super) fn create_from_course(
    sets: &mut Vec<UserWordSet>,
    name: &str,
    word_ids: &[i32],
    source: CourseWordSetSource,
) -> Result<(), String> {
    if !valid_course_source(&source) {
        return Err("Invalid course Word Set source".to_owned());
    }
    if sets.iter().any(|set| set.source.as_ref() == Some(&source)) {
        return Err("Course Word Set already acquired".to_owned());
    }
    let mut candidate = sets.clone();
    create_with_words(&mut candidate, name, word_ids)?;
    if let Some(set) = candidate.last_mut() {
        set.source = Some(source);
    }
    validate(&candidate)?;
    *sets = candidate;
    Ok(())
}

pub fn acquired_source(sets: &[UserWordSet], source: &CourseWordSetSource) -> bool {
    sets.iter().any(|set| set.source.as_ref() == Some(source))
}

pub(super) fn rename(sets: &mut [UserWordSet], id: &WordSetId, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !valid_set_name(name) {
        return Err("Enter a name (1–64 characters)".to_owned());
    }
    if sets.iter().any(|set| &set.id != id && set.name == name) {
        return Err("Word Set names must be unique".to_owned());
    }
    let set = find_mut(sets, id)?;
    set.name = name.to_owned();
    Ok(())
}

pub(super) fn delete(sets: &mut Vec<UserWordSet>, id: &WordSetId) -> Result<(), String> {
    let index = sets
        .iter()
        .position(|set| &set.id == id)
        .ok_or("Word Set not found")?;
    sets.remove(index);
    Ok(())
}

pub fn export(sets: &[UserWordSet]) -> Result<String, String> {
    validate(sets)?;
    serde_json::to_string_pretty(sets).map_err(|error| error.to_string())
}

pub(super) fn merge_import(sets: &mut Vec<UserWordSet>, raw: &str) -> Result<usize, String> {
    let incoming = decode(raw)?;
    let mut merged = sets.clone();
    let mut added = 0;
    for new_set in incoming {
        if let Some(existing) = merged.iter_mut().find(|set| set.id == new_set.id) {
            if existing.name != new_set.name || existing.source != new_set.source {
                return Err("Imported Word Set ID has a conflicting name".to_owned());
            }
            let mut words = existing.word_ids.clone();
            words.extend(new_set.word_ids);
            words.sort_unstable();
            words.dedup();
            existing.word_ids = words;
        } else if merged.iter().any(|set| set.name == new_set.name) {
            return Err("Imported Word Set name belongs to a different ID".to_owned());
        } else {
            merged.push(new_set);
            added += 1;
        }
    }
    validate(&merged)?;
    *sets = merged;
    Ok(added)
}

pub fn practice_snapshot<'a>(
    sets: &'a [UserWordSet],
    selected: &str,
) -> Result<Option<&'a [i32]>, String> {
    if selected.is_empty() {
        return Ok(None);
    }
    let id: WordSetId = selected.parse()?;
    let set = find(sets, &id).ok_or("Selected Word Set no longer exists")?;
    if set
        .word_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .len()
        < MIN_PRACTICE_WORDS
    {
        return Err(format!(
            "Practice requires at least {MIN_PRACTICE_WORDS} distinct playable words in the selected Word Set."
        ));
    }
    if set.word_ids.len() > 128 {
        return Err("Shared practice links currently support up to 128 words per set.".to_owned());
    }
    Ok(Some(&set.word_ids))
}

pub(super) fn browse_snapshot(sets: &[UserWordSet], selected: &str) -> Result<Option<Vec<i32>>, String> {
    let Some(index) = selected.strip_prefix("saved:") else {
        return Ok(None);
    };
    let id: WordSetId = index.parse()?;
    let set = find(sets, &id).ok_or("Selected Word Set no longer exists")?;
    Ok(Some(set.word_ids.clone()))
}

pub(super) fn toggle_word(sets: &mut [UserWordSet], set_id: &WordSetId, id: i32) -> Result<(), String> {
    if id <= 0 {
        return Err("Invalid word ID".to_owned());
    }
    let set = find_mut(sets, set_id)?;
    match set.word_ids.binary_search(&id) {
        Ok(position) => {
            set.word_ids.remove(position);
        }
        Err(position) if set.word_ids.len() < MAX_WORDS => {
            set.word_ids.insert(position, id);
        }
        Err(_) => return Err("Word Set contains too many words".to_owned()),
    }
    Ok(())
}



