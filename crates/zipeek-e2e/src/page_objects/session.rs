use crate::HarnessResult;
use crate::e2e_ensure;
use super::browser::persisted_json;

use crate::page_objects::WebDriverActions;
use thirtyfour::prelude::*;

pub const REMINDER: &str = "[data-unfinished-session]";
pub const RESUME: &str = "[data-unfinished-session] a[href*='/practice/session/']";
pub const END: &str = "[data-unfinished-session] button";
pub const DISMISS: &str = "[data-unfinished-session] button[aria-label='Dismiss session reminder']";

pub async fn reminder(driver: &WebDriver) -> WebDriverResult<WebElement> {
    driver.query_named(REMINDER, "Session - reminder").await
}

pub async fn dismiss(driver: &WebDriver) -> WebDriverResult<()> {
    driver
        .query_named(DISMISS, "Session - dismiss")
        .await?
        .click()
        .await?;
    Ok(())
}

pub async fn resume(driver: &WebDriver) -> WebDriverResult<()> {
    driver
        .query_named(RESUME, "Session - resume")
        .await?
        .click()
        .await?;
    driver
        .query_named("[data-practice-local-session]", "Session - resumed session")
        .await?;
    Ok(())
}

pub async fn end(driver: &WebDriver) -> WebDriverResult<()> {
    driver
        .query_named("[data-practice-session-blocked] button[aria-label='Delete saved session'], [data-unfinished-session] [data-practice-recovery-discard]", "Session - delete saved session")
        .await?
        .click()
        .await?;
    Ok(())
}

pub async fn compact_workspace(driver: &WebDriver) -> HarnessResult<()> {
    let compact = driver.execute_async(
        "const done = arguments[arguments.length - 1]; const deadline = performance.now() + 2000; function check() { const toolbar = document.querySelector('[data-practice-session-toolbar]'); const progress = toolbar?.querySelector('[data-creature-progress]'); const leave = toolbar?.querySelector('[data-practice-leave] a'); const surface = document.querySelector('[data-practice-exercise-surface]'); let valid = false; if (toolbar && progress && leave && surface) { const t = toolbar.getBoundingClientRect(), p = progress.getBoundingClientRect(), l = leave.getBoundingClientRect(), s = surface.getBoundingClientRect(); valid = s.top >= p.bottom && s.top - p.bottom <= 32 && Math.abs(l.left - s.left) <= 48 && l.right <= p.right && l.bottom <= t.bottom && document.documentElement.scrollWidth <= innerWidth; } if (valid || performance.now() >= deadline) done(valid); else requestAnimationFrame(check); } check();",
        vec![],
    ).await?.convert::<bool>()?;
    e2e_ensure!(
        compact,
        "Practice toolbar and exercise must stay close without horizontal overflow"
    );
    Ok(())
}

pub async fn current_position(driver: &WebDriver) -> HarnessResult<usize> {
    let url = driver.current_url().await?;
    let id = url.fragment().and_then(|path| path.strip_prefix("/practice/session/")).and_then(|id| id.split(['?', '/']).next()).ok_or("No current UUID session route")?;
    if id.len() != 36 || !id.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'-') {
        return Err(format!("Invalid current session identifier {id:?}").into());
    }
    let stored = persisted_json(driver, &format!("zipeek.practice.session.v1.{id}")).await?.ok_or("Current session is missing from storage")?;
    let current = stored["current"].as_u64().ok_or("Saved session has no numeric current position")?;
    usize::try_from(current).map_err(|error| format!("Saved session position exceeds platform limits: {error}").into())
}
