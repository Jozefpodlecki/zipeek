use wasm_bindgen::JsValue;
use web_sys::Url;

use crate::{
    AppServices, RuntimeKind, ServiceFactory,
    tauri::{Command, commands},
};

#[derive(Clone)]
pub struct ImageService(pub(crate) AppServices);

pub fn desktop_mode() -> Result<bool, String> {
    Ok(ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .image()
        .desktop_mode())
}

impl ImageService {
    pub fn desktop_mode(&self) -> bool {
        self.0.runtime() == RuntimeKind::Desktop
    }

    async fn invoke<C: Command>(&self, property: Option<(&str, &str)>) -> Result<JsValue, String> {
        let args = match property {
            Some(("prompt", value)) => serde_json::json!({ "prompt": value }),
            None => serde_json::json!({}),
            _ => return Err("Unsupported native image argument".into()),
        };
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .invoke_raw(C::NAME, &args)
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn health(&self) -> Result<String, String> {
        self.invoke::<commands::ImageHealth>(None)
            .await?
            .as_string()
            .ok_or_else(|| "Invalid image health response".to_owned())
    }

    pub async fn generate(&self, prompt: &str) -> Result<String, String> {
        let id = self
            .invoke::<commands::ImageGenerate>(Some(("prompt", prompt)))
            .await?
            .as_string()
            .ok_or("Image service did not return a stored image identifier")?;
        stored_image_url(&id)
    }
}

pub async fn health() -> Result<String, String> {
    ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .image()
        .health()
        .await
}

pub async fn generate(prompt: &str) -> Result<String, String> {
    ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .image()
        .generate(prompt)
        .await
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

pub fn release_blob_url(url: &str) {
    if url.starts_with("blob:") {
        let _ = Url::revoke_object_url(url);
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
