use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, File, FileSystemDirectoryHandle, FileSystemFileHandle};

use crate::contracts::validate_learning_snapshot_size;
use super::super::{JsInteropError, personal_storage::PERSONAL_DATABASE_PATH};
use super::SnapshotError;

pub(super) async fn read_snapshot_bytes(document: &Document) -> Result<Vec<u8>, SnapshotError> {
    let window = document.default_view().ok_or(SnapshotError::MissingWindow)?;
    let storage = window.navigator().storage();
    let storage_value: &JsValue = storage.as_ref();
    if storage_value.is_undefined() || storage_value.is_null() {
        return Err(SnapshotError::StorageUnavailable);
    }
    let root = JsFuture::from(storage.get_directory())
        .await
        .map_err(|error| JsInteropError::new("Opening private storage", error))?
        .dyn_into::<FileSystemDirectoryHandle>()
        .map_err(|_| SnapshotError::UnexpectedResponse("opening private storage"))?;
    let name = PERSONAL_DATABASE_PATH
        .strip_prefix("opfs://")
        .ok_or(SnapshotError::InvalidPath)?;
    let handle = JsFuture::from(root.get_file_handle(name))
        .await
        .map_err(|error| JsInteropError::new("Opening snapshot file", error))?
        .dyn_into::<FileSystemFileHandle>()
        .map_err(|_| SnapshotError::UnexpectedResponse("opening snapshot file"))?;
    let file = JsFuture::from(handle.get_file())
        .await
        .map_err(|error| JsInteropError::new("Reading snapshot file", error))?
        .dyn_into::<File>()
        .map_err(|_| SnapshotError::UnexpectedResponse("reading snapshot file"))?;
    let size = file.size();
    if !size.is_finite() || size < 0.0 || size.fract() != 0.0 || size >= u64::MAX as f64 {
        return Err(SnapshotError::InvalidSize);
    }
    let size = size as u64;
    validate_learning_snapshot_size(size).map_err(SnapshotError::SizeLimit)?;
    let buffer = JsFuture::from(file.array_buffer())
        .await
        .map_err(|error| JsInteropError::new("Reading snapshot bytes", error))?
        .dyn_into::<ArrayBuffer>()
        .map_err(|_| SnapshotError::UnexpectedResponse("reading snapshot bytes"))?;
    let bytes = Uint8Array::new(buffer.as_ref());
    if u64::from(bytes.length()) != size {
        return Err(SnapshotError::Changed);
    }
    Ok(bytes.to_vec())
}
