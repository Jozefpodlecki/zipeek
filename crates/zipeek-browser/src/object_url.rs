use wasm_bindgen::JsValue;
use web_sys::{Blob, Url};

pub(crate) struct ObjectUrl(String);

impl ObjectUrl {
    pub(crate) fn from_blob(blob: &Blob) -> Result<Self, JsValue> {
        Ok(Self(Url::create_object_url_with_blob(blob)?))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl Drop for ObjectUrl {
    fn drop(&mut self) {
        let _ = Url::revoke_object_url(&self.0);
    }
}
