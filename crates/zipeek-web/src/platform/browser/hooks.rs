use yew::prelude::*;

#[hook]
pub(crate) fn use_browser_window() -> web_sys::Window {
    use_context::<web_sys::Window>().expect("Application window provider is required")
}

#[hook]
pub(crate) fn use_browser_document() -> web_sys::Document {
    use_context::<web_sys::Document>().expect("Application document provider is required")
}

#[hook]
pub(crate) fn use_document_root() -> zipeek_browser::document::BrowserDocument {
    use_context::<zipeek_browser::document::BrowserDocument>().expect("Application browser document provider is required")
}

#[hook]
pub(crate) fn use_browser_navigator() -> web_sys::Navigator {
    use_context::<web_sys::Navigator>().expect("Application navigator provider is required")
}
