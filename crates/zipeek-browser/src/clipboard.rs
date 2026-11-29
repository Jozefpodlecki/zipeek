use web_sys::Clipboard;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

pub async fn copy_hanzi(clipboard: &Clipboard, text: &str) -> Result<(), JsValue> {
    if text.trim().is_empty() {
        return Err(JsValue::from_str("No Chinese text to copy"));
    }
    let value = JsValue::from(clipboard.clone());
    if value.is_undefined() || value.is_null() {
        return Err(JsValue::from_str(
            "Clipboard is unavailable. Use HTTPS or localhost.",
        ));
    }
    JsFuture::from(clipboard.write_text(text)).await?;
    Ok(())
}
