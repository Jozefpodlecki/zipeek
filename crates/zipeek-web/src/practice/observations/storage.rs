use web_sys::Storage;
use zipeek_application::practice::observations::{
    ObservationJournalError, ObservationJournalPort, ObservationRead, PracticeObservation,
    erase_observations, read_observation_inbox, record_observation,
};
use zipeek_browser::{
    js_interop::JsInteropError,
    storage::{KeyInventory, StorageGeneration},
};

use super::error::ObservationStorageError;

type StorageResult<T> = Result<T, ObservationStorageError>;

struct BrowserJournal<'a> {
    storage: &'a Storage,
    generation: Option<&'a StorageGeneration>,
}

impl BrowserJournal<'_> {
    fn ensure_current(&self) -> StorageResult<()> {
        if let Some(generation) = self.generation {
            generation.ensure_current()?;
        }
        Ok(())
    }
}

impl ObservationJournalPort for BrowserJournal<'_> {
    type Error = ObservationStorageError;

    fn keys(&self) -> StorageResult<Vec<String>> {
        self.ensure_current()?;
        let inventory = KeyInventory::capture(
            self.storage,
            "Enumerating Practice observations",
            "Enumerating Practice observations",
        )
        .map_err(ObservationStorageError::BrowserStorage)?;
        if !inventory.is_complete() {
            return Err(ObservationJournalError::InboxChanged.into());
        }
        Ok(inventory.into_keys())
    }

    fn read(&self, key: &str, operation: ObservationRead) -> StorageResult<Option<String>> {
        self.ensure_current()?;
        let context = match operation {
            ObservationRead::Read => "Reading Practice observations",
            ObservationRead::Verify => "Verifying Practice observations",
        };
        self.storage
            .get_item(key)
            .map_err(|error| JsInteropError::new(context, error).into())
    }

    fn write(&self, key: &str, value: &str) -> StorageResult<()> {
        self.ensure_current()?;
        self.storage
            .set_item(key, value)
            .map_err(|error| JsInteropError::new("Saving Practice observations", error).into())
    }

    fn remove(&self, key: &str) -> StorageResult<()> {
        self.ensure_current()?;
        self.storage
            .remove_item(key)
            .map_err(|error| JsInteropError::new("Erasing Practice observations", error).into())
    }
}

pub fn record(
    storage: &Storage,
    observation: &PracticeObservation,
    generation: Option<&StorageGeneration>,
) -> StorageResult<()> {
    record_observation(
        &BrowserJournal {
            storage,
            generation,
        },
        observation,
    )
}

pub fn read_inbox(storage: &Storage) -> StorageResult<Vec<PracticeObservation>> {
    read_observation_inbox(&BrowserJournal {
        storage,
        generation: None,
    })
}

pub fn erase(storage: &Storage) -> StorageResult<()> {
    erase_observations(&BrowserJournal {
        storage,
        generation: None,
    })
}
