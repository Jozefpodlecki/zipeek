use web_sys::Storage;

use crate::js_interop::JsInteropError;

/// Enumeration is not a transactional snapshot. Callers may compare successive
/// key inventories or verify values, and must retain their own write lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyInventory {
    keys: Vec<String>,
    count: u32,
}

impl KeyInventory {
    pub fn capture(
        storage: &Storage,
        count_operation: &'static str,
        key_operation: &'static str,
    ) -> Result<Self, JsInteropError> {
        let count = storage.length().map_err(|error| JsInteropError::new(count_operation, error))?;
        let mut keys = Vec::with_capacity(count as usize);
        for index in 0..count {
            if let Some(key) = storage.key(index).map_err(|error| JsInteropError::new(key_operation, error))? {
                keys.push(key);
            }
        }
        keys.sort_unstable();
        keys.dedup();
        Ok(Self { keys, count })
    }

    pub fn is_complete(&self) -> bool {
        self.keys.len() == self.count as usize
    }

    pub fn into_keys(self) -> Vec<String> {
        self.keys
    }
}

#[derive(Debug, thiserror::Error)]
pub enum KeyMutationError {
    #[error("Cannot read {key} before mutation: {error}")]
    Read { key: String, error: String },
    #[error("Storage mutation failed: {operation}; rollback {rollback}")]
    PartialRollback { operation: String, rollback: String },
}

/// Apply local key changes with best-effort rollback. This is not an atomic
/// transaction; the caller owns cross-tab exclusion and higher-level rollback.
pub fn commit_key_changes(storage: &Storage, changes: &[(&str, Option<String>)]) -> Result<(), KeyMutationError> {
    let previous = changes.iter().map(|(key, _)| {
        storage.get_item(key).map(|value| (*key, value)).map_err(|error| KeyMutationError::Read {
            key: (*key).to_owned(), error: format!("{error:?}"),
        })
    }).collect::<Result<Vec<_>, _>>()?;
    for (index, (key, value)) in changes.iter().enumerate() {
        let result = match value {
            Some(value) => storage.set_item(key, value),
            None => storage.remove_item(key),
        };
        if let Err(error) = result {
            let mut failures = Vec::new();
            for (old_key, old_value) in previous[..=index].iter().rev() {
                let restored = match old_value {
                    Some(value) => storage.set_item(old_key, value),
                    None => storage.remove_item(old_key),
                };
                if let Err(rollback_error) = restored {
                    failures.push(format!("{old_key}: {rollback_error:?}"));
                }
            }
            return Err(KeyMutationError::PartialRollback {
                operation: format!("{key}: {error:?}"),
                rollback: if failures.is_empty() { "succeeded".into() } else { format!("failed for {}", failures.join(", ")) },
            });
        }
    }
    Ok(())
}
