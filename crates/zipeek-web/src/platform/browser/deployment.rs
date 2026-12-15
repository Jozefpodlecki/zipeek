use zipeek_plugin_web::contexts::browser::use_browser_window;
use crate::platform::service_hooks::use_native_storage;
use yew::hook;
use zipeek_application::onboarding::desktop_download_available;

#[hook]
pub fn use_landing_download_available() -> bool {
    let window = use_browser_window();
    let native_storage = use_native_storage();
    let location = window.location();
    let (Ok(protocol), Ok(hostname), Ok(port), Ok(pathname)) = (
        location.protocol(),
        location.hostname(),
        location.port(),
        location.pathname(),
    ) else {
        return false;
    };
    desktop_download_available(native_storage, &protocol, &hostname, &port, &pathname)
}
