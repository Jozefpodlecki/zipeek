mod deployment;
pub mod learning_events;
pub mod storage_events;

pub use deployment::use_landing_download_available;
pub use zipeek_plugin_web::contexts::browser::{
    use_browser_document, use_browser_navigator, use_browser_window, use_clipboard,
    use_document_root, use_static_assets,
};

mod history_retention;
pub use history_retention::BrowserHistoryRetention;
