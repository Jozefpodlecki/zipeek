use gloo::timers::callback::Timeout;
use wasm_bindgen::JsCast;
use web_sys::{Blob, Document, HtmlAnchorElement, Url};

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct BrowserDownloadError(String);

pub fn download_blob(document: &Document, blob: &Blob, filename: &str) -> Result<(), BrowserDownloadError> {
        let link: HtmlAnchorElement = document
            .create_element("a")
            .map_err(|error| BrowserDownloadError(format!("{error:?}")))?
            .unchecked_into();
        let url = Url::create_object_url_with_blob(blob)
            .map_err(|error| BrowserDownloadError(format!("{error:?}")))?;
        link.set_href(&url);
        link.set_download(filename);
        link.click();
        Timeout::new(1000, move || {
            if let Err(error) = Url::revoke_object_url(&url) {
                log::warn!("Could not release export URL: {error:?}");
            }
        })
        .forget();
        Ok(())
}
