use thiserror::Error;
use uuid::Uuid;
use web_sys::{Storage, Window};
use zipeek_db::wasm::JsInteropError;

const KEY: &str = "zipeek.installation.v1";
const ONBOARDING_KEY: &str = "zipeek.external-reset.onboarding.v1";

#[derive(Debug, Error)]
pub enum StorageGenerationError {
    #[error(transparent)]
    Browser(#[from] JsInteropError),
    #[error("The application installation has changed")]
    Changed,
    #[error("The application installation marker is invalid")]
    Invalid,
    #[error("Session storage is unavailable")]
    SessionUnavailable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StorageGeneration {
    storage: Storage,
    identity: Uuid,
}

impl StorageGeneration {
    pub fn initialize(storage: &Storage) -> Result<Self, StorageGenerationError> {
        let identity = match read_identity(storage)? {
            Some(identity) => identity,
            None => {
                let identity = Uuid::now_v7();
                storage
                    .set_item(KEY, &identity.to_string())
                    .map_err(|error| JsInteropError::new("Saving installation identity", error))?;
                read_identity(storage)?.ok_or(StorageGenerationError::Changed)?
            }
        };
        Ok(Self {
            storage: storage.clone(),
            identity,
        })
    }

    pub fn ensure_current(&self) -> Result<(), StorageGenerationError> {
        if read_identity(&self.storage)? == Some(self.identity) {
            Ok(())
        } else {
            Err(StorageGenerationError::Changed)
        }
    }
}

fn read_identity(storage: &Storage) -> Result<Option<Uuid>, StorageGenerationError> {
    storage
        .get_item(KEY)
        .map_err(|error| JsInteropError::new("Reading installation identity", error))?
        .map(|value| Uuid::parse_str(&value).map_err(|_| StorageGenerationError::Invalid))
        .transpose()
}

fn session_storage(window: &Window) -> Result<Storage, StorageGenerationError> {
    window
        .session_storage()
        .map_err(|error| JsInteropError::new("Opening session storage", error))?
        .ok_or(StorageGenerationError::SessionUnavailable)
}

pub fn reset_onboarding_pending(window: &Window) -> Result<bool, StorageGenerationError> {
    Ok(session_storage(window)?
        .get_item(ONBOARDING_KEY)
        .map_err(|error| JsInteropError::new("Reading reset onboarding state", error))?
        .is_some())
}

pub fn finish_reset_onboarding(window: &Window) -> Result<(), StorageGenerationError> {
    session_storage(window)?
        .remove_item(ONBOARDING_KEY)
        .map_err(|error| JsInteropError::new("Completing reset onboarding", error))?;
    Ok(())
}

pub fn reload_for_onboarding(window: &Window) -> Result<(), StorageGenerationError> {
    session_storage(window)?
        .set_item(ONBOARDING_KEY, "pending")
        .map_err(|error| JsInteropError::new("Saving reset onboarding state", error))?;
    let location = window.location();
    let mut url = location
        .href()
        .map_err(|error| JsInteropError::new("Reading application URL", error))?;
    url.truncate(url.find('#').unwrap_or(url.len()));
    url.push_str("#/");
    location
        .replace(&url)
        .map_err(|error| JsInteropError::new("Returning to application home", error))?;
    location
        .reload()
        .map_err(|error| JsInteropError::new("Reloading application", error))?;
    Ok(())
}
