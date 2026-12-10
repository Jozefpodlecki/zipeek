use web_sys::Storage;
use zipeek_application::practice::observations::{
    ObservationJournalError, ObservationJournalPort, ObservationRead, PracticeObservation,
    erase_observations, read_observation_inbox, record_observation,
};
use zipeek_browser::{js_interop::JsInteropError, storage::KeyInventory};

use super::error::ObservationStorageError;

type StorageResult<T> = Result<T, ObservationStorageError>;

struct BrowserJournal<'a>(&'a Storage);

impl ObservationJournalPort for BrowserJournal<'_> {
    type Error = ObservationStorageError;

    fn keys(&self) -> StorageResult<Vec<String>> {
        let inventory = KeyInventory::capture(
            self.0, "Enumerating Practice observations", "Enumerating Practice observations",
        ).map_err(ObservationStorageError::BrowserStorage)?;
        if !inventory.is_complete() {
            return Err(ObservationJournalError::InboxChanged.into());
        }
        Ok(inventory.into_keys())
    }

    fn read(&self, key: &str, operation: ObservationRead) -> StorageResult<Option<String>> {
        let context = match operation {
            ObservationRead::Read => "Reading Practice observations",
            ObservationRead::Verify => "Verifying Practice observations",
        };
        self.0.get_item(key).map_err(|error| JsInteropError::new(context, error).into())
    }

    fn write(&self, key: &str, value: &str) -> StorageResult<()> {
        self.0.set_item(key, value)
            .map_err(|error| JsInteropError::new("Saving Practice observations", error).into())
    }

    fn remove(&self, key: &str) -> StorageResult<()> {
        self.0.remove_item(key)
            .map_err(|error| JsInteropError::new("Erasing Practice observations", error).into())
    }
}

pub fn record(storage: &Storage, observation: &PracticeObservation) -> StorageResult<()> {
    record_observation(&BrowserJournal(storage), observation)
}

pub fn read_inbox(storage: &Storage) -> StorageResult<Vec<PracticeObservation>> {
    read_observation_inbox(&BrowserJournal(storage))
}

pub fn erase(storage: &Storage) -> StorageResult<()> {
    erase_observations(&BrowserJournal(storage))
}
