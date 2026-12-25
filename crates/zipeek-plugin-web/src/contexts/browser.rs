use web_sys::{Document, Navigator, Window};
use yew::prelude::*;
#[cfg(feature = "presentation")]
use zipeek_browser::clipboard::BrowserClipboard;
use zipeek_browser::document::*;
use zipeek_browser::static_assets::StaticAssetClient;

#[hook]
pub fn use_browser_window() -> Window {
    use_context::<Window>().expect("Application window provider is required")
}

#[hook]
pub fn use_browser_document() -> Document {
    use_context::<Document>().expect("Application document provider is required")
}

#[hook]
pub fn use_document_root() -> BrowserDocument {
    use_context::<BrowserDocument>().expect("Application browser document provider is required")
}

#[hook]
pub fn use_browser_navigator() -> Navigator {
    use_context::<Navigator>().expect("Application navigator provider is required")
}

#[hook]
pub fn use_static_assets() -> StaticAssetClient {
    use_context::<StaticAssetClient>()
        .expect("Application static asset client provider is required")
}

#[hook]
pub fn use_scroller() -> Scroller {
    let document = use_browser_document();
    let window = use_browser_window();
    Scroller::new(document, window)
}

/// Acquire the shared clipboard capability from the application navigator context.
#[cfg(feature = "presentation")]
#[hook]
pub fn use_clipboard() -> BrowserClipboard {
    BrowserClipboard::new(use_browser_navigator())
}
