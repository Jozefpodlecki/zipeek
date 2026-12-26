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

fn write_saved(storage: &Storage, ids: &BTreeSet<WordId>) -> Result<(), String> {
    let values: Vec<i32> = ids.iter().map(|id| id.as_i32()).collect();
    let json = serde_json::to_string(&values)
        .map_err(|error| format!("Cannot serialize excluded words: {error}"))?;
    storage
        .set_item(EXCLUSIONS_KEY, &json)
        .map_err(|error| format!("Could not save excluded words: {error:?}"))
}

#[derive(Debug, thiserror::Error)]
enum ExclusionMutationError {
    #[error(transparent)]
    Lock(#[from] zipeek_browser::storage::BrowserLockError),
    #[error("{0}")]
    Storage(String),
}

async fn mutate_saved(
    storage: Storage,
    change: Option<(WordId, bool)>,
) -> Result<BTreeSet<WordId>, String> {
    use zipeek_browser::storage::{BrowserLockService, LockManager};
    let window = web_sys::window().ok_or("Browser window unavailable")?;
    let locks = LockManager::from_navigator(&window.navigator())
        .map(BrowserLockService::new)
        .map_err(|error| error.to_string())?;
    locks
        .exclusive("zipeek-exclusions", move || async move {
            if let Some((id, include)) = change {
                let mut ids =
                    read_saved_checked(&storage).map_err(ExclusionMutationError::Storage)?;
                if include {
                    ids.insert(id);
                } else {
                    ids.remove(&id);
                }
                write_saved(&storage, &ids).map_err(ExclusionMutationError::Storage)?;
                Ok::<_, ExclusionMutationError>(ids)
            } else {
                storage.remove_item(EXCLUSIONS_KEY).map_err(|error| {
                    ExclusionMutationError::Storage(format!(
                        "Could not reset exclusions: {error:?}"
                    ))
                })?;
                Ok(BTreeSet::new())
            }
        })
        .await
        .map_err(|error| error.to_string())
}

pub async fn change_saved(
    storage: &Storage,
    id: WordId,
    include: bool,
) -> Result<BTreeSet<WordId>, String> {
    mutate_saved(storage.clone(), Some((id, include))).await
}

pub async fn reset_saved(storage: &Storage) -> Result<(), String> {
    mutate_saved(storage.clone(), None).await.map(|_| ())
}
