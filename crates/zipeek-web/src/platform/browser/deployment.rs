use super::hooks::use_browser_window;
use crate::platform::service_hooks::use_is_desktop;
use yew::hook;
use zipeek_application::onboarding::desktop_download_available;

#[hook]
pub fn use_landing_download_available() -> bool {
    let window = use_browser_window();
    let is_desktop = use_is_desktop();
    let location = window.location();
    let (Ok(protocol), Ok(hostname), Ok(port), Ok(pathname)) = (
        location.protocol(),
        location.hostname(),
        location.port(),
        location.pathname(),
    ) else {
        return false;
    };
    desktop_download_available(is_desktop, &protocol, &hostname, &port, &pathname)
}
