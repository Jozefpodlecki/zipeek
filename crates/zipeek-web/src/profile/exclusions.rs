use std::collections::BTreeSet;
use web_sys::Storage;
use zipeek_core::WordId;

pub const EXCLUSIONS_KEY: &str = "zipeek.excluded_words";

pub fn read_saved(storage: &Storage) -> BTreeSet<WordId> {
    read_saved_checked(storage).unwrap_or_else(|error| {
        log::warn!("{error}");
        BTreeSet::new()
    })
}

pub fn read_saved_checked(storage: &Storage) -> Result<BTreeSet<WordId>, String> {
    let Some(value) = storage
        .get_item(EXCLUSIONS_KEY)
        .map_err(|error| format!("Could not read saved exclusions: {error:?}"))?
    else {
        return Ok(BTreeSet::new());
    };
    if value.len() > 2 * 1024 * 1024 {
        return Err("Saved exclusions exceed the supported size limit".to_owned());
    }
    let serde_json::Value::Array(values) =
        serde_json::from_str(&value).map_err(|error| error.to_string())?
    else {
        return Err("Saved exclusions must be a JSON array of WordIds".to_owned());
    };
    Ok(values
        .into_iter()
        .filter_map(|value| {
            let id = value.as_i64().and_then(|id| WordId::try_from(id).ok());
            if id.is_none() && cfg!(debug_assertions) {
                log::warn!("Ignoring invalid saved exclusion: {value}");
            }
            id
        })
        .collect())
}

pub fn write_saved(storage: &Storage, ids: &BTreeSet<WordId>) -> Result<(), String> {
    let values: Vec<i32> = ids.iter().map(|id| id.as_i32()).collect();
    let json = serde_json::to_string(&values)
        .map_err(|error| format!("Cannot serialize excluded words: {error}"))?;
    storage
        .set_item(EXCLUSIONS_KEY, &json)
        .map_err(|error| format!("Could not save excluded words: {error:?}"))
}

pub fn reset_saved(storage: &Storage) -> Result<(), String> {
    storage
        .remove_item(EXCLUSIONS_KEY)
        .map_err(|error| format!("Could not reset saved exclusions: {error:?}"))
}
