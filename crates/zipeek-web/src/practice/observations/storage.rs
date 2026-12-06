use web_sys::Storage;

use super::{
    error::{ObservationStorageError, StorageOperation},
    model::PracticeObservation,
};

pub const OBSERVATION_PREFIX: &str = "zipeek.practice.observation.v1.";
const MAX_OBSERVATION_BYTES: usize = 64 * 1024;

type StorageResult<T> = Result<T, ObservationStorageError>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ObservationKey(String);

impl ObservationKey {
    fn for_step(step_id: &str) -> Self {
        Self(format!("{OBSERVATION_PREFIX}{step_id}"))
    }

    fn parse(raw: String) -> Option<Self> {
        raw.starts_with(OBSERVATION_PREFIX).then_some(Self(raw))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn record(storage: &Storage, observation: &PracticeObservation) -> StorageResult<()> {
    let encoded = observation.encoded()?;
    if encoded.len() > MAX_OBSERVATION_BYTES {
        return Err(ObservationStorageError::TooLarge);
    }
    let key = ObservationKey::for_step(&observation.step_id);
    match storage
        .get_item(key.as_str())
        .map_err(|error| ObservationStorageError::browser(StorageOperation::Read, error))?
    {
        Some(existing) if existing == encoded => Ok(()),
        Some(_) => Err(ObservationStorageError::Conflict),
        None => {
            storage
                .set_item(key.as_str(), &encoded)
                .map_err(|error| ObservationStorageError::browser(StorageOperation::Write, error))?;
            let committed = storage
                .get_item(key.as_str())
                .map_err(|error| ObservationStorageError::browser(StorageOperation::Verify, error))?;
            match committed.as_deref() {
                Some(value) if value == encoded => Ok(()),
                Some(_) => Err(ObservationStorageError::Conflict),
                None => Err(ObservationStorageError::Missing),
            }
        }
    }
}

fn observation_keys(storage: &Storage) -> StorageResult<Vec<ObservationKey>> {
    let count = storage
        .length()
        .map_err(|error| ObservationStorageError::browser(StorageOperation::Enumerate, error))?;
    let mut keys = Vec::new();
    for index in 0..count {
        if let Some(key) = storage
            .key(index)
            .map_err(|error| ObservationStorageError::browser(StorageOperation::Enumerate, error))?
            .and_then(ObservationKey::parse)
        {
            keys.push(key);
        }
    }
    keys.sort_unstable();
    keys.dedup();
    Ok(keys)
}

pub fn read_inbox(storage: &Storage) -> StorageResult<Vec<PracticeObservation>> {
    let keys = observation_keys(storage)?;
    let mut observations = Vec::with_capacity(keys.len());
    let mut raw_records = Vec::with_capacity(keys.len());
    for key in &keys {
        let raw = storage
            .get_item(key.as_str())
            .map_err(|error| ObservationStorageError::browser(StorageOperation::Read, error))?
            .ok_or(ObservationStorageError::Missing)?;
        if raw.len() > MAX_OBSERVATION_BYTES {
            return Err(ObservationStorageError::TooLarge);
        }
        let observation = PracticeObservation::decoded(&raw)?;
        if *key != ObservationKey::for_step(&observation.step_id) {
            return Err(ObservationStorageError::KeyMismatch);
        }
        observations.push(observation);
        raw_records.push((key.clone(), raw));
    }
    if observation_keys(storage)? != keys {
        return Err(ObservationStorageError::InboxChanged);
    }
    for (key, original) in &raw_records {
        if storage
            .get_item(key.as_str())
            .map_err(|error| ObservationStorageError::browser(StorageOperation::Verify, error))?
            .as_deref()
            != Some(original.as_str())
        {
            return Err(ObservationStorageError::InboxChanged);
        }
    }
    observations.sort_by(|a, b| {
        a.finished_at_ms
            .cmp(&b.finished_at_ms)
            .then_with(|| a.step_id.cmp(&b.step_id))
    });
    Ok(observations)
}

pub fn erase(storage: &Storage) -> StorageResult<()> {
    for key in observation_keys(storage)? {
        storage
            .remove_item(key.as_str())
            .map_err(|error| ObservationStorageError::browser(StorageOperation::Erase, error))?;
    }
    Ok(())
}
