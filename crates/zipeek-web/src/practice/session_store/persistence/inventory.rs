use zipeek_application::practice::session::{
    PracticeSessionInventory, SessionInventoryPort, SessionStateError, clear_invalid_sessions,
    inspect_inventory,
};
use zipeek_browser::js_interop::JsInteropError;
use zipeek_browser::storage::KeyInventory;

use super::super::PracticeSessionError;
use super::PracticeSessionStore;

impl PracticeSessionStore {
    pub async fn clear_invalid_sessions(&self) -> Result<usize, PracticeSessionError> {
        let store = self.clone();
        self.locked(move || async move { store.clear_invalid_sessions_locked() })
            .await
    }

    pub fn recoverable_sessions(&self) -> Result<PracticeSessionInventory, PracticeSessionError> {
        inspect_inventory(self)
    }

    fn clear_invalid_sessions_locked(&self) -> Result<usize, PracticeSessionError> {
        clear_invalid_sessions(self)
    }
}

impl SessionInventoryPort for PracticeSessionStore {
    type Error = PracticeSessionError;

    fn inventory_keys(&self) -> Result<Vec<String>, PracticeSessionError> {
        self.ensure_current()?;
        let inventory = KeyInventory::capture(
            &self.storage,
            "Enumerating Practice sessions",
            "Reading Practice session key",
        )?;
        if !inventory.is_complete() {
            return Err(PracticeSessionError::State(SessionStateError::OutOfDate));
        }
        self.ensure_current()?;
        Ok(inventory.into_keys())
    }

    fn read_record(&self, key: &str) -> Result<Option<String>, Self::Error> {
        self.ensure_current()?;
        self.storage
            .get_item(key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error).into())
    }
}
