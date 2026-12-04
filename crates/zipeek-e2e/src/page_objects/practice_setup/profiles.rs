use crate::{
    HarnessResult,
    page_objects::{WebDriverActions, WebElementQueryActions},
};
use thirtyfour::prelude::*;

pub async fn save(driver: &WebDriver, name: &str) -> HarnessResult<()> {
    driver.click("[data-practice-save-profile] summary").await?;
    let input = driver.query_single("#practice-profile-name").await?;
    input.clear().await?;
    input.send_keys(name).await?;
    driver.click("[data-practice-profile-save]").await?;
    driver
        .query(By::Css("[data-practice-profile-saved]"))
        .with_text(name.to_owned())
        .single()
        .await?;
    Ok(())
}

pub async fn load(driver: &WebDriver, name: &str) -> HarnessResult<()> {
    let card = driver
        .query(By::Css("[data-practice-saved-profiles] li"))
        .with_text(name.to_owned())
        .single()
        .await?;
    card.query_single("[data-practice-profile-load]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-practice-step-panel='summary']")
        .await?;
    driver
        .query(By::Css("[data-practice-profile-active]"))
        .with_text(name.to_owned())
        .single()
        .await?;
    Ok(())
}
