use crate::platform::browser::{await_js, js_call, js_options, js_property};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::{Navigator, Storage, Window};

use super::policy::{owns_private_entry, owns_storage_key};
use zipeek_services::message;

#[wasm_bindgen(inline_js = r#"
export async function acquireAppStorageSession() {
    if (!navigator.locks) return;
    await new Promise((ready, reject) => {
        navigator.locks.request('zipeek-app-storage-session', {mode: 'shared'}, () => {
            ready();
            return new Promise(release => window.addEventListener('pagehide', release, {once: true}));
        }).catch(reject);
    });
}
"#)]
unsafe extern "C" {
    #[wasm_bindgen(catch, js_name = acquireAppStorageSession)]
    pub async fn acquire_storage_session() -> Result<JsValue, JsValue>;
}

pub async fn private_directory(navigator: &Navigator) -> Result<JsValue, String> {
    let storage = js_property(navigator.as_ref(), "storage")?;
    await_js(js_call(&storage, "getDirectory", &[])?).await
}

async fn owned_private_entries(directory: &JsValue) -> Result<Vec<String>, String> {
    let iterator = js_call(directory, "keys", &[])?;
    let mut names = Vec::new();
    loop {
        let next = await_js(js_call(&iterator, "next", &[])?).await?;
        if js_property(&next, "done")?.as_bool() == Some(true) {
            return Ok(names);
        }
        let name = js_property(&next, "value")?
            .as_string()
            .ok_or("Invalid private storage entry")?;
        if owns_private_entry(&name) {
            names.push(name);
        }
    }
}

pub async fn clear_private_data(directory: &JsValue) -> Result<(), String> {
    for name in owned_private_entries(directory).await? {
        await_js(js_call(
            directory,
            "removeEntry",
            &[
                JsValue::from_str(&name),
                js_options("recursive", &JsValue::TRUE)?,
            ],
        )?)
        .await?;
    }
    if !owned_private_entries(directory).await?.is_empty() {
        return Err("Zipeek private storage was not completely cleared".into());
    }
    Ok(())
}

fn owned_keys(storage: &Storage) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for index in 0..storage.length().map_err(message)? {
        if let Some(key) = storage.key(index).map_err(message)?
            && owns_storage_key(&key)
        {
            keys.push(key);
        }
    }
    Ok(keys)
}

pub fn clear_storage(storage: &Storage) -> Result<(), String> {
    for key in owned_keys(storage)? {
        storage.remove_item(&key).map_err(message)?;
    }
    if !owned_keys(storage)?.is_empty() {
        return Err("Zipeek settings were not completely cleared".into());
    }
    Ok(())
}

pub fn session_storage(window: &Window) -> Result<Storage, String> {
    window
        .session_storage()
        .map_err(message)?
        .ok_or_else(|| "Session storage is unavailable".into())
}
