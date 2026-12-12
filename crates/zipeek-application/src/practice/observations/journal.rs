use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
use std::{error::Error, fmt};

use super::{
    MAX_OBSERVATION_BYTES, OBSERVATION_PREFIX, PracticeObservation, PracticeObservationError,
};

#[derive(Debug)]
pub enum ObservationJournalError {
    Observation(PracticeObservationError),
    TooLarge,
    Conflict,
    Missing,
    KeyMismatch,
    InboxChanged,
}

impl From<PracticeObservationError> for ObservationJournalError {
    fn from(error: PracticeObservationError) -> Self {
        Self::Observation(error)
    }
}

impl Display for ObservationJournalError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Observation(error) => write!(f, "{error}"),
            Self::TooLarge => f.write_str("Practice observation exceeds the storage limit"),
            Self::Conflict => f.write_str("Conflicting previously saved Practice observation"),
            Self::Missing => {
                f.write_str("Practice observation disappeared during inbox enumeration")
            }
            Self::KeyMismatch => {
                f.write_str("Practice observation key does not match its identity")
            }
            Self::InboxChanged => f.write_str("Practice observation inbox changed during read"),
        }
    }
}

impl Error for ObservationJournalError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Observation(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationRead {
    Read,
    Verify,
}

pub trait ObservationJournalPort {
    type Error: From<ObservationJournalError>;

    fn keys(&self) -> Result<Vec<String>, Self::Error>;
    fn read(&self, key: &str, operation: ObservationRead) -> Result<Option<String>, Self::Error>;
    fn write(&self, key: &str, value: &str) -> Result<(), Self::Error>;
    fn remove(&self, key: &str) -> Result<(), Self::Error>;
}

fn observation_key(step_id: &str) -> String {
    format!("{OBSERVATION_PREFIX}{step_id}")
}

fn observation_keys<P: ObservationJournalPort>(port: &P) -> Result<Vec<String>, P::Error> {
    let mut keys = port.keys()?;
    keys.retain(|key| key.starts_with(OBSERVATION_PREFIX));
    keys.sort_unstable();
    Ok(keys)
}

pub fn record_observation<P: ObservationJournalPort>(
    port: &P,
    observation: &PracticeObservation,
) -> Result<(), P::Error> {
    let encoded = observation
        .encoded()
        .map_err(ObservationJournalError::from)?;
    if encoded.len() > MAX_OBSERVATION_BYTES {
        return Err(ObservationJournalError::TooLarge.into());
    }
    let key = observation_key(&observation.step_id);
    match port.read(&key, ObservationRead::Read)? {
        Some(existing) if existing == encoded => Ok(()),
        Some(_) => Err(ObservationJournalError::Conflict.into()),
        None => {
            port.write(&key, &encoded)?;
            match port.read(&key, ObservationRead::Verify)?.as_deref() {
                Some(value) if value == encoded => Ok(()),
                Some(_) => Err(ObservationJournalError::Conflict.into()),
                None => Err(ObservationJournalError::Missing.into()),
            }
        }
    }
}

pub fn read_observation_inbox<P: ObservationJournalPort>(
    port: &P,
) -> Result<Vec<PracticeObservation>, P::Error> {
    let keys = observation_keys(port)?;
    let mut observations = Vec::with_capacity(keys.len());
    let mut raw_records = Vec::with_capacity(keys.len());
    for key in &keys {
        let raw = port
            .read(key, ObservationRead::Read)?
            .ok_or(ObservationJournalError::Missing)?;
        if raw.len() > MAX_OBSERVATION_BYTES {
            return Err(ObservationJournalError::TooLarge.into());
        }
        let observation =
            PracticeObservation::decoded(&raw).map_err(ObservationJournalError::from)?;
        if *key != observation_key(&observation.step_id) {
            return Err(ObservationJournalError::KeyMismatch.into());
        }
        observations.push(observation);
        raw_records.push(raw);
    }
    if observation_keys(port)? != keys {
        return Err(ObservationJournalError::InboxChanged.into());
    }
    for (key, original) in keys.iter().zip(&raw_records) {
        if port.read(key, ObservationRead::Verify)?.as_deref() != Some(original.as_str()) {
            return Err(ObservationJournalError::InboxChanged.into());
        }
    }
    observations.sort_by(|a, b| {
        a.finished_at_ms
            .cmp(&b.finished_at_ms)
            .then_with(|| a.step_id.cmp(&b.step_id))
    });
    Ok(observations)
}

pub fn erase_observations<P: ObservationJournalPort>(port: &P) -> Result<(), P::Error> {
    for key in observation_keys(port)? {
        port.remove(&key)?;
    }
    Ok(())
}
