use js_sys::{ArrayBuffer, Uint8Array};
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, File, FileSystemDirectoryHandle, FileSystemFileHandle, StorageManager};

use super::{JsInteropError, browser_api::method};

#[derive(Debug, Error)]
pub enum PrivateStorageError {
    #[error("Browser window is unavailable")]
    MissingWindow,
    #[error("Origin private storage is unavailable")]
    Unavailable,
    #[error("Unexpected browser response while {0}")]
    UnexpectedResponse(&'static str),
    #[error("Invalid private file size")]
    InvalidSize,
    #[error(transparent)]
    Browser(#[from] JsInteropError),
}

#[derive(Clone)]
pub struct PrivateStorage(StorageManager);
pub struct PrivateDirectory(FileSystemDirectoryHandle);
pub struct PrivateFile(File);

impl PrivateStorage {
    pub fn new(document: &Document) -> Result<Self, PrivateStorageError> {
        let window = document.default_view().ok_or(PrivateStorageError::MissingWindow)?;
        if !window.is_secure_context() {
            return Err(PrivateStorageError::Unavailable);
        }
        let storage = window.navigator().storage();
        let value: &JsValue = storage.as_ref();
        if value.is_null() || value.is_undefined() || method(value, "getDirectory").is_err() {
            return Err(PrivateStorageError::Unavailable);
        }
        Ok(Self(storage))
    }

    pub async fn root(&self) -> Result<PrivateDirectory, PrivateStorageError> {
        let root = JsFuture::from(self.0.get_directory())
            .await
            .map_err(|error| JsInteropError::new("Opening private storage", error))?
            .dyn_into::<FileSystemDirectoryHandle>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("opening private storage"))?;
        Ok(PrivateDirectory(root))
    }

    pub async fn open_file(&self, name: &str) -> Result<PrivateFile, PrivateStorageError> {
        self.root().await?.open_file(name).await
    }
}

impl PrivateDirectory {
    pub async fn open_file(&self, name: &str) -> Result<PrivateFile, PrivateStorageError> {
        let handle = JsFuture::from(self.0.get_file_handle(name))
            .await
            .map_err(|error| JsInteropError::new("Opening private file", error))?
            .dyn_into::<FileSystemFileHandle>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("opening private file"))?;
        let file = JsFuture::from(handle.get_file())
            .await
            .map_err(|error| JsInteropError::new("Reading private file", error))?
            .dyn_into::<File>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("reading private file"))?;
        Ok(PrivateFile(file))
    }
}

impl PrivateFile {
    pub fn size(&self) -> Result<u64, PrivateStorageError> {
        let size = self.0.size();
        if !size.is_finite() || size < 0.0 || size.fract() != 0.0 || size >= u64::MAX as f64 {
            return Err(PrivateStorageError::InvalidSize);
        }
        Ok(size as u64)
    }

    pub async fn read_bytes(&self) -> Result<Vec<u8>, PrivateStorageError> {
        let buffer = JsFuture::from(self.0.array_buffer())
            .await
            .map_err(|error| JsInteropError::new("Reading private file bytes", error))?
            .dyn_into::<ArrayBuffer>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("reading private file bytes"))?;
        Ok(Uint8Array::new(buffer.as_ref()).to_vec())
    }
}
