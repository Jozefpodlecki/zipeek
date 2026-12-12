use super::error::PersonalDataError;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::JsValue;
use web_sys::{Blob, Document};
use zipeek_application::personal_data::backup;
use zipeek_browser::files::{BrowserFilePickerError, download_blob, pick_file, read_file_text};
use zipeek_db::contracts::validate_learning_snapshot_size;

pub fn download(document: &Document, raw: &str) -> Result<(), PersonalDataError> {
    backup::parse(raw)?;
    let data = Array::new();
    data.push(&JsValue::from_str(raw));
    let blob = Blob::new_with_str_sequence(&data).map_err(|error| {
        PersonalDataError::File(format!("Cannot construct JSON file: {error:?}"))
    })?;
    download_blob(document, &blob, "zipeek-learning.json")
        .map_err(|error| PersonalDataError::File(error.to_string()))
}

pub fn download_learning_database(
    document: &Document,
    bytes: &[u8],
) -> Result<(), PersonalDataError> {
    validate_learning_snapshot_size(bytes.len() as u64).map_err(PersonalDataError::File)?;
    let data = Array::new();
    data.push(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence(&data).map_err(PersonalDataError::from)?;
    download_blob(document, &blob, "zipeek-learning.duckdb")
        .map_err(|error| PersonalDataError::File(error.to_string()))
}

pub async fn pick(document: &Document) -> Result<String, PersonalDataError> {
    let Some(file) = pick_file(document, ".json,application/json")
        .await
        .map_err(picker_error)?
    else {
        return Ok(String::new());
    };
    if file.size() > backup::MAX_IMPORT_BYTES as f64 {
        return Err(PersonalDataError::InvalidBackup(
            "Backup exceeds the 2 MB limit".into(),
        ));
    }
    let contents = read_file_text(&file).await.map_err(picker_error)?;
    backup::parse(&contents)?;
    Ok(contents)
}

fn picker_error(error: BrowserFilePickerError) -> PersonalDataError {
    match error {
        BrowserFilePickerError::Browser(value) => value.into(),
        BrowserFilePickerError::TextUnavailable => {
            PersonalDataError::File("Backup text unavailable".into())
        }
        other => PersonalDataError::File(other.to_string()),
    }
}
