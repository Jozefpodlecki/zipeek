use web_sys::StorageManager;
use web_sys::{Storage, Window};
use zipeek_browser::storage::{PrivateDirectory, PrivateStorage};

use super::policy::{owns_private_entry, owns_storage_key};
use zipeek_services::message;

pub async fn private_directory(storage: StorageManager) -> Result<PrivateDirectory, String> {
    PrivateStorage::new(storage)
        .map_err(|error| error.to_string())?
        .root()
        .await
        .map_err(|error| error.to_string())
}

async fn owned_private_entries(directory: &PrivateDirectory) -> Result<Vec<String>, String> {
    Ok(directory
        .list(usize::MAX)
        .await
        .map_err(|error| error.to_string())?
        .entries
        .into_iter()
        .filter(|entry| owns_private_entry(&entry.name))
        .map(|entry| entry.name)
        .collect())
}

pub async fn clear_private_data(directory: &PrivateDirectory) -> Result<(), String> {
    for name in owned_private_entries(directory).await? {
        directory
            .remove(&name, true)
            .await
            .map_err(|error| error.to_string())?;
    }
    if !owned_private_entries(directory).await?.is_empty() {
        return Err("Zipeek private storage was not completely cleared".into());
    }
    Ok(())
}

fn owned_keys(storage: &Storage) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for index in 0..storage.length().map_err(message)? {
        if let Some(key) = storage.key(index).map_err(message)?
            && owns_storage_key(&key)
        {
            keys.push(key);
        }
    }
    Ok(keys)
}

pub fn clear_storage(storage: &Storage) -> Result<(), String> {
    for key in owned_keys(storage)? {
        storage.remove_item(&key).map_err(message)?;
    }
    if !owned_keys(storage)?.is_empty() {
        return Err("Zipeek settings were not completely cleared".into());
    }
    Ok(())
}

pub fn session_storage(window: &Window) -> Result<Storage, String> {
    window
        .session_storage()
        .map_err(message)?
        .ok_or_else(|| "Session storage is unavailable".into())
}
