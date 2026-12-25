use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Clipboard, Navigator};

#[derive(Clone, Debug)]
pub enum ClipboardError {
    Unavailable,
    EmptyText,
    InvalidText,
    Rejected(JsValue),
}

/// Browser clipboard capability. Resolve availability at operation time.
#[derive(Clone)]
pub struct BrowserClipboard {
    navigator: Navigator,
}

impl BrowserClipboard {
    pub fn new(navigator: Navigator) -> Self {
        Self { navigator }
    }

    fn clipboard(&self) -> Result<Clipboard, ClipboardError> {
        let clipboard = self.navigator.clipboard();
        let value = JsValue::from(clipboard.clone());
        if value.is_undefined() || value.is_null() {
            return Err(ClipboardError::Unavailable);
        }
        Ok(clipboard)
    }

    pub async fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
        let clipboard = self.clipboard()?;
        JsFuture::from(clipboard.write_text(text))
            .await
            .map_err(ClipboardError::Rejected)?;
        Ok(())
    }

    pub async fn write_nonempty_text(&self, text: &str) -> Result<(), ClipboardError> {
        if text.trim().is_empty() {
            return Err(ClipboardError::EmptyText);
        }
        self.write_text(text).await
    }

    pub async fn read_text(&self) -> Result<String, ClipboardError> {
        let clipboard = self.clipboard()?;
        JsFuture::from(clipboard.read_text())
            .await
            .map_err(ClipboardError::Rejected)?
            .as_string()
            .ok_or(ClipboardError::InvalidText)
    }
}
