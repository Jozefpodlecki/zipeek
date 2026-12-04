use super::browser::persisted_json;
use crate::HarnessResult;
use crate::e2e_ensure;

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
    let compact = driver
        .execute_async(
            include_str!("../../fixtures/browser_probes/page_objects/session_compact_01.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(
        compact,
        "Practice toolbar and exercise must stay close without horizontal overflow"
    );
    Ok(())
}

pub async fn current_position(driver: &WebDriver) -> HarnessResult<usize> {
    let url = driver.current_url().await?;
    let id = url
        .fragment()
        .and_then(|path| path.strip_prefix("/practice/session/"))
        .and_then(|id| id.split(['?', '/']).next())
        .ok_or("No current UUID session route")?;
    if id.len() != 36
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(format!("Invalid current session identifier {id:?}").into());
    }
    let stored = persisted_json(driver, &format!("zipeek.practice.session.v1.{id}"))
        .await?
        .ok_or("Current session is missing from storage")?;
    let current = stored["current"]
        .as_u64()
        .ok_or("Saved session has no numeric current position")?;
    usize::try_from(current)
        .map_err(|error| format!("Saved session position exceeds platform limits: {error}").into())
}
