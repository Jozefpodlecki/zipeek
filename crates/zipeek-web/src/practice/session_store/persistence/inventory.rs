use zipeek_browser::storage::KeyInventory;
use zipeek_application::practice::session::SessionStateError;
use super::super::{PracticeSessionError};
use zipeek_application::practice::session::{SESSION_KEY_PREFIX};
use zipeek_application::practice::session::decode_stored_session;
use zipeek_application::practice::session::{PracticeSessionInventory, inventory_keys_match};
use super::PracticeSessionStore;
use zipeek_browser::js_interop::JsInteropError;

impl PracticeSessionStore {
    pub async fn clear_invalid_sessions(&self) -> Result<usize, PracticeSessionError> {
        let store = self.clone();
        self.locked(move || async move { store.clear_invalid_sessions_locked() })
            .await
    }

    fn inventory_keys(&self) -> Result<Vec<String>, PracticeSessionError> {
        let inventory = KeyInventory::capture(&self.storage, "Enumerating Practice sessions", "Reading Practice session key")?;
        if !inventory.is_complete() {
            return Err(PracticeSessionError::State(SessionStateError::OutOfDate));
        }
        Ok(inventory.into_keys())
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
                .ok_or(PracticeSessionError::State(SessionStateError::OutOfDate))?;
            inventory.add_record(id, &raw);
        }
        inventory_keys_match(&keys, &self.inventory_keys()?)?;
        inventory.order_for_recovery();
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
                Err(PracticeSessionError::State(SessionStateError::OutOfDate))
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
