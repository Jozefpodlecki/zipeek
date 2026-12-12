use std::env::var_os;
use std::ffi::OsStr;

use crate::harness::{BrowserKind, ChromeDevTools};
use std::time::Duration;

use thirtyfour::prelude::*;

use super::HarnessResult;
use super::server::OfficialPagesBrowser;

fn visible_browser_requested(value: Option<&OsStr>) -> bool {
    value == Some(OsStr::new("1"))
}

async fn configure_timeouts(driver: &WebDriver) -> WebDriverResult<()> {
    driver.set_script_timeout(Duration::from_secs(60)).await?;
    driver.set_implicit_wait_timeout(Duration::ZERO).await?;
    driver
        .set_page_load_timeout(Duration::from_secs(60))
        .await?;
    Ok(())
}

pub(super) async fn start(
    kind: BrowserKind,
    official_pages: Option<&OfficialPagesBrowser>,
) -> HarnessResult<WebDriver> {
    match kind {
        BrowserKind::Chrome => start_chrome(official_pages).await,
        BrowserKind::Firefox => start_firefox().await,
    }
}

async fn start_chrome(official_pages: Option<&OfficialPagesBrowser>) -> HarnessResult<WebDriver> {
    let mut capabilities = DesiredCapabilities::chrome();
    if !visible_browser_requested(var_os("ZIPEEK_E2E_VISIBLE").as_deref()) {
        capabilities.set_headless()?;
    }
    capabilities.add_arg("--window-size=1280,1000")?;
    capabilities.add_arg("--disable-backgrounding-occluded-windows")?;
    capabilities.add_arg("--use-fake-device-for-media-stream")?;
    capabilities.add_arg("--use-fake-ui-for-media-stream")?;
    if let Some(origin) = official_pages {
        capabilities.add_arg("--no-proxy-server")?;
        capabilities.add_arg("--disable-quic")?;
        capabilities.add_arg(&format!(
            "--host-resolver-rules=MAP jozefpodlecki.dev 127.0.0.1:{}, MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1",
            origin.port
        ))?;
        capabilities.add_arg(&format!(
            "--ignore-certificate-errors-spki-list={}",
            origin.certificate_pin
        ))?;
    }
    let driver = WebDriver::managed(capabilities)
        .offline_mode(var_os("ZIPEEK_E2E_OFFLINE").as_deref() == Some(OsStr::new("1")))
        .await?;

    let setup = async {
        configure_timeouts(&driver).await?;
        ChromeDevTools::new(&driver).network_enabled().await?;
        WebDriverResult::Ok(())
    }
    .await;
    if let Err(error) = setup {
        let _ = driver.quit().await;
        return Err(error.into());
    }
    Ok(driver)
}

async fn start_firefox() -> HarnessResult<WebDriver> {
    let mut capabilities = DesiredCapabilities::firefox();
    if !visible_browser_requested(var_os("ZIPEEK_E2E_VISIBLE").as_deref()) {
        capabilities.set_headless()?;
    }
    let driver = WebDriver::managed(capabilities)
        .offline_mode(var_os("ZIPEEK_E2E_OFFLINE").as_deref() == Some(OsStr::new("1")))
        .await?;
    let setup = async {
        configure_timeouts(&driver).await?;
        driver.set_window_rect(0, 0, 1280, 1000).await?;
        WebDriverResult::Ok(())
    }
    .await;
    if let Err(error) = setup {
        let _ = driver.quit().await;
        return Err(error.into());
    }
    Ok(driver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_browser_is_explicit_opt_in() {
        assert!(!visible_browser_requested(None));
        assert!(!visible_browser_requested(Some(OsStr::new("true"))));
        assert!(!visible_browser_requested(Some(OsStr::new("0"))));
        assert!(visible_browser_requested(Some(OsStr::new("1"))));
    }
}
