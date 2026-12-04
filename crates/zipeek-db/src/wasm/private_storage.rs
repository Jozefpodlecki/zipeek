use js_sys::{Array, ArrayBuffer, Object, Uint8Array};
use std::string::FromUtf8Error;
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Document, DomException, File, FileSystemDirectoryHandle, FileSystemFileHandle,
    FileSystemGetFileOptions, FileSystemHandle, FileSystemHandleKind, FileSystemRemoveOptions,
    FileSystemWritableFileStream, StorageEstimate, StorageManager,
};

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
    #[error("Invalid private storage filename")]
    InvalidName,
    #[error("Private file exceeds the {limit}-byte limit")]
    TooLarge { limit: u64 },
    #[error("Private file is not valid UTF-8: {0}")]
    InvalidUtf8(#[from] FromUtf8Error),
    #[error("{operation}; abort also failed: {cleanup}")]
    WriteCleanup {
        #[source]
        operation: Box<PrivateStorageError>,
        cleanup: Box<PrivateStorageError>,
    },
    #[error(transparent)]
    Browser(#[from] JsInteropError),
}

#[derive(Clone)]
pub struct PrivateStorage(StorageManager);
pub struct PrivateDirectory(FileSystemDirectoryHandle);
pub struct PrivateFile(File);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivateEntryKind {
    File,
    Directory,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateEntry {
    pub name: String,
    pub kind: PrivateEntryKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateDirectoryListing {
    pub entries: Vec<PrivateEntry>,
    pub truncated: bool,
}

fn validate_name(name: &str) -> Result<(), PrivateStorageError> {
    if name.is_empty() || matches!(name, "." | "..") || name.contains(['/', '\\', '\0']) {
        return Err(PrivateStorageError::InvalidName);
    }
    Ok(())
}

impl PrivateStorage {
    pub fn new(document: &Document) -> Result<Self, PrivateStorageError> {
        let window = document
            .default_view()
            .ok_or(PrivateStorageError::MissingWindow)?;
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

    pub async fn estimate(&self) -> Result<StorageEstimate, PrivateStorageError> {
        let promise = self
            .0
            .estimate()
            .map_err(|error| JsInteropError::new("Estimating private storage", error))?;
        let estimate = JsFuture::from(promise)
            .await
            .map_err(|error| JsInteropError::new("Estimating private storage", error))?
            .dyn_into::<Object>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("estimating private storage"))?;
        Ok(estimate.unchecked_into())
    }
}

impl PrivateDirectory {
    async fn file_handle(
        &self,
        name: &str,
        create: bool,
    ) -> Result<FileSystemFileHandle, PrivateStorageError> {
        validate_name(name)?;
        let options = FileSystemGetFileOptions::new();
        options.set_create(create);
        let handle = JsFuture::from(self.0.get_file_handle_with_options(name, &options))
            .await
            .map_err(|error| JsInteropError::new("Opening private file", error))?
            .dyn_into::<FileSystemFileHandle>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("opening private file"))?;
        Ok(handle)
    }

    pub async fn open_file(&self, name: &str) -> Result<PrivateFile, PrivateStorageError> {
        let handle = self.file_handle(name, false).await?;
        let file = JsFuture::from(handle.get_file())
            .await
            .map_err(|error| JsInteropError::new("Reading private file", error))?
            .dyn_into::<File>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("reading private file"))?;
        Ok(PrivateFile(file))
    }

    pub async fn write_text(&self, name: &str, contents: &str) -> Result<(), PrivateStorageError> {
        let handle = self.file_handle(name, true).await?;
        let stream = JsFuture::from(handle.create_writable())
            .await
            .map_err(|error| JsInteropError::new("Opening private writable stream", error))?
            .dyn_into::<FileSystemWritableFileStream>()
            .map_err(|_| {
                PrivateStorageError::UnexpectedResponse("opening private writable stream")
            })?;
        let operation = async {
            let promise = stream
                .write_with_str(contents)
                .map_err(|error| JsInteropError::new("Writing private file", error))?;
            JsFuture::from(promise)
                .await
                .map_err(|error| JsInteropError::new("Writing private file", error))?;
            JsFuture::from(stream.close())
                .await
                .map_err(|error| JsInteropError::new("Closing private file", error))?;
            Ok::<(), PrivateStorageError>(())
        }
        .await;
        match operation {
            Ok(()) => Ok(()),
            Err(operation) => match JsFuture::from(stream.abort()).await {
                Ok(_) => Err(operation),
                Err(error) => Err(PrivateStorageError::WriteCleanup {
                    operation: Box::new(operation),
                    cleanup: Box::new(JsInteropError::new("Aborting private file", error).into()),
                }),
            },
        }
    }

    pub async fn remove(&self, name: &str, recursive: bool) -> Result<(), PrivateStorageError> {
        validate_name(name)?;
        let options = FileSystemRemoveOptions::new();
        options.set_recursive(recursive);
        match JsFuture::from(self.0.remove_entry_with_options(name, &options)).await {
            Ok(_) => Ok(()),
            Err(error)
                if error
                    .dyn_ref::<DomException>()
                    .is_some_and(|exception| exception.name() == "NotFoundError") =>
            {
                Ok(())
            }
            Err(error) => Err(JsInteropError::new("Removing private entry", error).into()),
        }
    }

    pub async fn list(&self, limit: usize) -> Result<PrivateDirectoryListing, PrivateStorageError> {
        let iterator = self.0.entries();
        let mut entries = Vec::new();
        let truncated = loop {
            let next = iterator
                .next_iterator()
                .map_err(|error| JsInteropError::new("Listing private directory", error))?;
            let next = JsFuture::from(next)
                .await
                .map_err(|error| JsInteropError::new("Listing private directory", error))?;
            if next.done() {
                break false;
            }
            if entries.len() == limit {
                break true;
            }
            let pair = next
                .value()
                .dyn_into::<Array>()
                .map_err(|_| PrivateStorageError::UnexpectedResponse("reading directory entry"))?;
            if pair.length() != 2 {
                return Err(PrivateStorageError::UnexpectedResponse(
                    "reading directory entry",
                ));
            }
            let name = pair
                .get(0)
                .as_string()
                .ok_or(PrivateStorageError::UnexpectedResponse(
                    "reading directory entry name",
                ))?;
            validate_name(&name)?;
            let handle = pair.get(1).dyn_into::<FileSystemHandle>().map_err(|_| {
                PrivateStorageError::UnexpectedResponse("reading directory entry handle")
            })?;
            let kind = match handle.kind() {
                FileSystemHandleKind::File => PrivateEntryKind::File,
                FileSystemHandleKind::Directory => PrivateEntryKind::Directory,
                _ => {
                    return Err(PrivateStorageError::UnexpectedResponse(
                        "reading directory entry kind",
                    ));
                }
            };
            entries.push(PrivateEntry { name, kind });
        };
        entries.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(PrivateDirectoryListing { entries, truncated })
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
        self.read_bytes_limited(u64::MAX).await
    }

    pub async fn read_bytes_limited(&self, limit: u64) -> Result<Vec<u8>, PrivateStorageError> {
        let size = self.size()?;
        if size > limit {
            return Err(PrivateStorageError::TooLarge { limit });
        }
        let buffer = JsFuture::from(self.0.array_buffer())
            .await
            .map_err(|error| JsInteropError::new("Reading private file bytes", error))?
            .dyn_into::<ArrayBuffer>()
            .map_err(|_| PrivateStorageError::UnexpectedResponse("reading private file bytes"))?;
        if u64::from(buffer.byte_length()) != size {
            return Err(PrivateStorageError::InvalidSize);
        }
        Ok(Uint8Array::new(buffer.as_ref()).to_vec())
    }

    pub async fn read_text(&self, limit: u64) -> Result<String, PrivateStorageError> {
        Ok(String::from_utf8(self.read_bytes_limited(limit).await?)?)
    }
}
