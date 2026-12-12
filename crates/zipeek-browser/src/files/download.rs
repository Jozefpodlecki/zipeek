use gloo::timers::callback::Timeout;
use wasm_bindgen::JsCast;
use web_sys::{Blob, Document, HtmlAnchorElement, Url};

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct BrowserDownloadError(String);

fn download_link(document: &Document) -> Result<HtmlAnchorElement, BrowserDownloadError> {
    document
        .create_element("a")
        .map(|element| element.unchecked_into())
        .map_err(|error| BrowserDownloadError(format!("{error:?}")))
}

fn start_download(link: &HtmlAnchorElement, url: &str, filename: &str) {
    link.set_href(url);
    link.set_download(filename);
    link.click();
}

pub fn download_blob(
    document: &Document,
    blob: &Blob,
    filename: &str,
) -> Result<(), BrowserDownloadError> {
    let link = download_link(document)?;
    let url = Url::create_object_url_with_blob(blob)
        .map_err(|error| BrowserDownloadError(format!("{error:?}")))?;
    start_download(&link, &url, filename);
    Timeout::new(1000, move || {
        if let Err(error) = Url::revoke_object_url(&url) {
            log::warn!("Could not release export URL: {error:?}");
        }
    })
    .forget();
    Ok(())
}

pub fn download_url(
    document: &Document,
    url: &str,
    filename: &str,
) -> Result<(), BrowserDownloadError> {
    let link = download_link(document)?;
    start_download(&link, url, filename);
    Ok(())
}
