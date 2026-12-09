use super::super::{PracticeSessionError, SESSION_KEY_PREFIX};
use super::super::codec::decode_stored_session;
use super::super::inventory::{PracticeSessionInventory, inventory_keys_match};
use super::PracticeSessionStore;
use zipeek_db::wasm::JsInteropError;

impl PracticeSessionStore {
    pub async fn clear_invalid_sessions(&self) -> Result<usize, PracticeSessionError> {
        let store = self.clone();
        self.locked(move || async move { store.clear_invalid_sessions_locked() })
            .await
    }

    fn inventory_keys(&self) -> Result<Vec<String>, PracticeSessionError> {
        let count = self
            .storage
            .length()
            .map_err(|error| JsInteropError::new("Enumerating Practice sessions", error))?;
        let mut keys = Vec::with_capacity(count as usize);
        for index in 0..count {
            let key = self
                .storage
                .key(index)
                .map_err(|error| JsInteropError::new("Reading Practice session key", error))?
                .ok_or(PracticeSessionError::OutOfDate)?;
            keys.push(key);
        }
        keys.sort_unstable();
        keys.dedup();
        if keys.len() != count as usize {
            return Err(PracticeSessionError::OutOfDate);
        }
        Ok(keys)
    }

    pub fn recoverable_sessions(&self) -> Result<PracticeSessionInventory, PracticeSessionError> {
        let keys = self.inventory_keys()?;
        let mut inventory = PracticeSessionInventory::default();
        for key in &keys {
            let Some(id) = key.strip_prefix(SESSION_KEY_PREFIX) else {
                continue;
            };
            let raw = self
                .storage
                .get_item(key)
                .map_err(|error| JsInteropError::new("Reading Practice session", error))?
                .ok_or(PracticeSessionError::OutOfDate)?;
            match decode_stored_session(id, &raw) {
                Ok(session) => inventory.sessions.push(session),
                Err(_) => {
                    inventory.invalid_records += 1;
                    inventory.invalid_ids.push(id.to_owned());
                }
            }
        }
        inventory_keys_match(&keys, &self.inventory_keys()?)?;
        inventory.sessions.sort_by(|left, right| {
            right
                .is_completed()
                .cmp(&left.is_completed())
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(inventory)
    }

    fn clear_invalid_sessions_locked(&self) -> Result<usize, PracticeSessionError> {
        let inventory = self.recoverable_sessions()?;
        for id in &inventory.invalid_ids {
            self.clear_invalid_record_key(id)?;
        }
        Ok(inventory.invalid_ids.len())
    }

    fn clear_invalid_record_key(&self, id: &str) -> Result<(), PracticeSessionError> {
        let key = format!("{SESSION_KEY_PREFIX}{id}");
        match self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
        {
            None => Ok(()),
            Some(raw) if decode_stored_session(id, &raw).is_ok() => {
                Err(PracticeSessionError::OutOfDate)
            }
            Some(_) => {
                self.storage
                    .remove_item(&key)
                    .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
                self.notifications.publish();
                Ok(())
            }
        }
    }
}
