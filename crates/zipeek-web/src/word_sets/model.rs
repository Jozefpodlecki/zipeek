use web_sys::Storage;
use zipeek_db::word_sets::validate;
pub use zipeek_db::word_sets::{MIN_PRACTICE_WORDS, UserWordSet, WordSetId, decode};
pub use zipeek_application::personal_data::word_sets::{export, find};

pub fn generate_id() -> Result<WordSetId, String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| format!("Cannot generate Word Set ID: {error}"))?;
    let id: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    id.parse()
}

pub const KEY: &str = "zipeek.user_word_sets.v1";
const ACTIVE_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";

pub fn active_dictionary_set(storage: &Storage) -> Option<WordSetId> {
    storage
        .get_item(ACTIVE_SET_KEY)
        .ok()
        .flatten()
        .and_then(|value| value.parse().ok())
}

pub fn set_active_dictionary_set(
    storage: &Storage,
    id: Option<&WordSetId>,
) -> Result<(), String> {
    match id {
        Some(id) => storage.set_item(ACTIVE_SET_KEY, id.as_str()),
        None => storage.remove_item(ACTIVE_SET_KEY),
    }
    .map_err(|_| "Could not save the active Dictionary Word Set".to_owned())
}

pub fn write(storage: &Storage, sets: &[UserWordSet]) -> Result<(), String> {
    validate(sets)?;
    let raw = serde_json::to_string(sets).map_err(|error| error.to_string())?;
    storage
        .set_item(KEY, &raw)
        .map_err(|_| "Could not save Word Sets".to_owned())
}

