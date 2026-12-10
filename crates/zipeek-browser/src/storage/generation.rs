use crate::js_interop::JsInteropError;
use thiserror::Error;
use uuid::Uuid;
use web_sys::{Storage, Window};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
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
    key: &'static str,
    identity: Uuid,
}

impl StorageGeneration {
    pub fn initialize(
        storage: &Storage,
        key: &'static str,
    ) -> Result<Self, StorageGenerationError> {
        let identity = match read_identity(storage, key)? {
            Some(identity) => identity,
            None => {
                let identity = Uuid::now_v7();
                storage
                    .set_item(key, &identity.to_string())
                    .map_err(|error| JsInteropError::new("Saving installation identity", error))?;
                read_identity(storage, key)?.ok_or(StorageGenerationError::Changed)?
            }
        };
        Ok(Self {
            storage: storage.clone(),
            key,
            identity,
        })
    }

    pub fn ensure_current(&self) -> Result<(), StorageGenerationError> {
        if read_identity(&self.storage, self.key)? == Some(self.identity) {
            Ok(())
        } else {
            Err(StorageGenerationError::Changed)
        }
    }
}

fn read_identity(storage: &Storage, key: &str) -> Result<Option<Uuid>, StorageGenerationError> {
    storage
        .get_item(key)
        .map_err(|error| JsInteropError::new("Reading installation identity", error))?
        .map(|value| Uuid::parse_str(&value).map_err(|_| StorageGenerationError::Invalid))
        .transpose()
}

pub fn session_storage(window: &Window) -> Result<Storage, StorageGenerationError> {
    window
        .session_storage()
        .map_err(|error| JsInteropError::new("Opening session storage", error))?
        .ok_or(StorageGenerationError::SessionUnavailable)
}
