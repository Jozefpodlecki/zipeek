use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use crate::services::tauri::{Command, TauriService, commands, message};

pub(super) fn desktop_mode() -> Result<bool, String> {
    let window = web_sys::window().ok_or("Window unavailable")?;
    let bridge = TauriService::new(&window);
    if let Ok(bridge) = bridge {
        if bridge.is_tauri().map_err(|error| error.to_string())? {
            return Ok(true);
        }
    }
    let desktop_assets = window
        .document()
        .and_then(|document| {
            document
                .query_selector("meta[name=zipeek-platform][content=desktop]")
                .ok()
                .flatten()
        })
        .is_some();
    if desktop_assets {
        return Err("Desktop image operations require the Tauri application. Open the desktop app rather than its frontend URL in a browser.".into());
    }
    Ok(false)
}

async fn invoke<C: Command>(property: Option<(&str, &str)>) -> Result<JsValue, String> {
    let args = match property {
        Some(("prompt", value)) => serde_json::json!({ "prompt": value }),
        None => serde_json::json!({}),
        _ => return Err("Unsupported native image argument".into()),
    };
    TauriService::shared()
        .map_err(|error| error.to_string())?
        .invoke_raw(C::NAME, &args)
        .await
        .map_err(|error| error.to_string())
}

pub(super) async fn health() -> Result<String, String> {
    invoke::<commands::ImageHealth>(None)
        .await?
        .as_string()
        .ok_or_else(|| "Invalid image health response".to_owned())
}

pub(super) async fn generate(prompt: &str) -> Result<String, String> {
    let id = invoke::<commands::ImageGenerate>(Some(("prompt", prompt)))
        .await?
        .as_string()
        .ok_or("Image service did not return a stored image identifier")?;
    stored_image_url(&id)
}

fn stored_image_url(id: &str) -> Result<String, String> {
    if id.len() != 36
        || !id.chars().enumerate().all(|(index, ch)| {
            if [8, 13, 18, 23].contains(&index) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        })
    {
        return Err("Image server returned an invalid persistent identifier".to_owned());
    }
    Ok(format!("http://127.0.0.1:1431/v1/images/{id}"))
}

pub(super) fn release_blob_url(url: &str) {
    if !url.starts_with("blob:") {
        return;
    }
    let Ok(url_type) = Reflect::get(&js_sys::global(), &JsValue::from_str("URL")) else {
        return;
    };
    let Ok(method) = Reflect::get(&url_type, &JsValue::from_str("revokeObjectURL")) else {
        return;
    };
    if let Ok(revoke) = method.dyn_into::<Function>() {
        let _ = revoke.call1(&url_type, &JsValue::from_str(url));
    }
}

#[cfg(test)]
mod tests {
    use super::stored_image_url;

    #[test]
    fn accepts_only_persistent_uuid_image_urls() {
        assert_eq!(
            stored_image_url("01234567-89ab-cdef-0123-456789abcdef").unwrap(),
            "http://127.0.0.1:1431/v1/images/01234567-89ab-cdef-0123-456789abcdef"
        );
        assert!(stored_image_url("../../../secret").is_err());
    }
}
