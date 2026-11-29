use super::backup::MAX_IMPORT_BYTES;
use super::backup::parse;

use crate::services::word_sets::WordSetId;

use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DomException, Navigator};

use super::error::PersonalDataError;

const SNAPSHOT_FILE: &str = "zipeek-learning-snapshot-v1.json";

fn describe(error: &JsValue) -> String {
    let name = Reflect::get(error, &JsValue::from_str("name"))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default();
    let message = Reflect::get(error, &JsValue::from_str("message"))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| format!("{error:?}"));
    format!("{name}: {message}")
}

fn property(object: &JsValue, name: &str) -> Result<JsValue, PersonalDataError> {
    Reflect::get(object, &JsValue::from_str(name)).map_err(|error| {
        PersonalDataError::Opfs(format!("Cannot read {name}: {}", describe(&error)))
    })
}

fn call(object: &JsValue, method: &str, args: &[JsValue]) -> Result<JsValue, PersonalDataError> {
    let function: Function = property(object, method)?
        .dyn_into()
        .map_err(|_| PersonalDataError::Opfs(format!("Browser does not support {method}")))?;
    let arguments = Array::new();
    for argument in args {
        arguments.push(argument);
    }
    function
        .apply(object, &arguments)
        .map_err(|error| PersonalDataError::Opfs(format!("{method} failed: {}", describe(&error))))
}

async fn invoke(
    object: &JsValue,
    method: &str,
    args: &[JsValue],
) -> Result<JsValue, PersonalDataError> {
    let value = call(object, method, args)?;
    JsFuture::from(Promise::resolve(&value))
        .await
        .map_err(|error| PersonalDataError::Opfs(format!("{method} failed: {}", describe(&error))))
}

fn storage(navigator: &Navigator) -> Result<JsValue, PersonalDataError> {
    let value = property(navigator.as_ref(), "storage")?;
    if value.is_null() || value.is_undefined() {
        return Err(PersonalDataError::Opfs(
            "Browser private storage is unavailable".into(),
        ));
    }
    Ok(value)
}

async fn directory(navigator: &Navigator) -> Result<JsValue, PersonalDataError> {
    invoke(&storage(navigator)?, "getDirectory", &[]).await
}

fn create_option() -> Result<JsValue, PersonalDataError> {
    let object = Object::new();
    Reflect::set(&object, &JsValue::from_str("create"), &JsValue::TRUE)
        .map_err(PersonalDataError::from)?;
    Ok(object.into())
}

async fn file_handle(
    root: &JsValue,
    name: &str,
    create: bool,
) -> Result<JsValue, PersonalDataError> {
    let args = if create {
        vec![JsValue::from_str(name), create_option()?]
    } else {
        vec![JsValue::from_str(name)]
    };
    invoke(root, "getFileHandle", &args).await
}

async fn read_file(root: &JsValue, name: &str) -> Result<String, PersonalDataError> {
    let handle = file_handle(root, name, false).await?;
    let file = invoke(&handle, "getFile", &[]).await?;
    if name == SNAPSHOT_FILE {
        let size = property(&file, "size")?.as_f64().ok_or_else(|| {
            PersonalDataError::Opfs("Private snapshot size is unavailable".into())
        })?;
        if !size.is_finite() || size < 0.0 || size > MAX_IMPORT_BYTES as f64 {
            return Err(PersonalDataError::InvalidBackup(
                "Backup exceeds the 2 MB limit".into(),
            ));
        }
    }
    invoke(&file, "text", &[])
        .await?
        .as_string()
        .ok_or_else(|| PersonalDataError::Opfs("File text was not a string".into()))
}

async fn write_file(root: &JsValue, name: &str, contents: &str) -> Result<(), PersonalDataError> {
    let handle = file_handle(root, name, true).await?;
    let stream = invoke(&handle, "createWritable", &[]).await?;
    let result = async {
        invoke(&stream, "write", &[JsValue::from_str(contents)]).await?;
        invoke(&stream, "close", &[]).await?;
        Ok(())
    }
    .await;
    if result.is_err() {
        let _ = invoke(&stream, "abort", &[]).await;
    }
    result
}

fn is_not_found(error: &JsValue) -> bool {
    error
        .dyn_ref::<DomException>()
        .is_some_and(|exception| exception.name() == "NotFoundError")
}

async fn remove_file(root: &JsValue, name: &str) -> Result<(), PersonalDataError> {
    let method: Function = property(root, "removeEntry")?
        .dyn_into()
        .map_err(|_| PersonalDataError::Opfs("Browser does not support removeEntry".into()))?;
    let promise = match method.call1(root, &JsValue::from_str(name)) {
        Ok(value) => value,
        Err(error) if is_not_found(&error) => return Ok(()),
        Err(error) => {
            return Err(PersonalDataError::Opfs(format!(
                "removeEntry failed: {}", describe(&error)
            )));
        }
    };
    match JsFuture::from(Promise::resolve(&promise)).await {
        Ok(_) => Ok(()),
        Err(error) if is_not_found(&error) => Ok(()),
        Err(error) => Err(PersonalDataError::Opfs(format!(
            "removeEntry failed: {}", describe(&error)
        ))),
    }
}

const MAX_DIRECTORY_ENTRIES: usize = 500;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OpfsEntry {
    pub(crate) name: String,
    pub(crate) kind: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OpfsStore {
    navigator: Navigator,
}

impl OpfsStore {
    pub(crate) fn new(navigator: Navigator) -> Self {
        Self { navigator }
    }

    pub(crate) async fn list_root(&self) -> Result<(Vec<OpfsEntry>, bool), PersonalDataError> {
        let root = directory(&self.navigator).await?;
        let iterator = call(&root, "entries", &[])?;
        let mut entries = Vec::new();
        loop {
            let result = invoke(&iterator, "next", &[]).await?;
            if property(&result, "done")?.as_bool() == Some(true) {
                entries.sort_by(|a: &OpfsEntry, b: &OpfsEntry| a.name.cmp(&b.name));
                return Ok((entries, false));
            }
            if entries.len() == MAX_DIRECTORY_ENTRIES {
                entries.sort_by(|a: &OpfsEntry, b: &OpfsEntry| a.name.cmp(&b.name));
                return Ok((entries, true));
            }
            let pair = Array::from(&property(&result, "value")?);
            if pair.length() != 2 {
                return Err(PersonalDataError::Opfs("Unexpected OPFS directory entry".into()));
            }
            let name = pair.get(0).as_string().ok_or_else(|| {
                PersonalDataError::Opfs("Invalid OPFS filename".into())
            })?;
            let kind = property(&pair.get(1), "kind")?.as_string().ok_or_else(|| {
                PersonalDataError::Opfs("Invalid OPFS entry kind".into())
            })?;
            entries.push(OpfsEntry { name, kind });
        }
    }

    pub async fn status(&self) -> Result<String, PersonalDataError> {
        let Ok(store) = storage(&self.navigator) else {
            return Ok("Private storage: unavailable".to_owned());
        };
        let estimate = invoke(&store, "estimate", &[]).await.ok();
        let size = |key| {
            estimate
                .as_ref()
                .and_then(|estimate| property(estimate, key).ok())
                .and_then(|value| value.as_f64())
                .map(|value| format!("{} MiB", (value / 1_048_576.0) as u64))
                .unwrap_or_else(|| "unknown".to_owned())
        };
        Ok(format!(
            "Private storage: available · Estimated origin usage: {} · Estimated quota: {}",
            size("usage"),
            size("quota")
        ))
    }

    pub async fn save(&self, contents: &str) -> Result<String, PersonalDataError> {
            parse(contents)?;
            let root = directory(&self.navigator).await?;
            write_file(&root, SNAPSHOT_FILE, contents).await?;
            Ok("Private browser snapshot saved. Keep a downloaded backup for device loss.".to_owned())
        }

    pub async fn read(&self) -> Result<String, PersonalDataError> {
            let root = directory(&self.navigator).await?;
            let contents = read_file(&root, SNAPSHOT_FILE).await?;
            parse(&contents)?;
            Ok(contents)
        }

    pub async fn delete(&self) -> Result<String, PersonalDataError> {
            let root = directory(&self.navigator).await?;
            remove_file(&root, SNAPSHOT_FILE).await?;
            Ok("Private browser snapshot deleted".to_owned())
        }

    pub async fn probe(&self) -> Result<String, PersonalDataError> {
            let root = directory(&self.navigator).await?;
            let token = WordSetId::generate()
                .map_err(PersonalDataError::Opfs)?
                .to_string();
            let filename = format!("zipeek-opfs-probe-{token}.tmp");
            let contents = format!("zipeek-opfs-roundtrip:{token}");
            let result = async {
                write_file(&root, &filename, &contents).await?;
                let found = read_file(&root, &filename).await?;
                if found != contents {
                    return Err(PersonalDataError::Opfs(
                        "Private storage readback mismatch".into(),
                    ));
                }
                Ok("Private storage write, close, reopen, and read verified for this session".to_owned())
            }
            .await;
            let cleanup = remove_file(&root, &filename).await;
            match (result, cleanup) {
                (Ok(message), Ok(())) => Ok(message),
                (Err(error), Ok(())) => Err(error),
                (Ok(_), Err(error)) => Err(error),
                (Err(error), Err(cleanup)) => Err(PersonalDataError::Opfs(format!(
                    "{error}; probe cleanup failed: {cleanup}"
                ))),
            }
        }
}
