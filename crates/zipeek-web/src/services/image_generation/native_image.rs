pub(super) use zipeek_services::image::{generate, health, release_blob_url};

pub(super) fn desktop_mode() -> Result<bool, String> {
    if zipeek_services::image::desktop_mode()? {
        return Ok(true);
    }
    let desktop_assets = web_sys::window()
        .and_then(|window| window.document())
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
