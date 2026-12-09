use wasm_bindgen::JsValue;
use web_sys::{Blob, Url};

pub(crate) struct ObjectUrl(Option<String>);

impl ObjectUrl {
    pub(crate) fn from_blob(blob: &Blob) -> Result<Self, JsValue> {
        Ok(Self(Some(Url::create_object_url_with_blob(blob)?)))
    }

    pub(crate) fn as_str(&self) -> &str {
        self.0.as_deref().unwrap_or_default()
    }

    pub(crate) fn into_string(mut self) -> String {
        self.0.take().unwrap_or_default()
    }
}

impl Drop for ObjectUrl {
    fn drop(&mut self) {
        if let Some(url) = self.0.take() {
            let _ = Url::revoke_object_url(&url);
        }
    }
}
