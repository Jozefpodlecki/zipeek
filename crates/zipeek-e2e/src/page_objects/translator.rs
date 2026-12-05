use crate::HarnessResult;
use crate::page_objects::WebDriverActions;
use thirtyfour::prelude::*;

pub const ROOT: &str = "[data-component='translate-sentence-page']";
pub const DIRECTION: &str = "[data-translation-direction]";
pub const INPUT: &str = "[data-translation-source]";
pub const SUBMIT: &str = "[data-translate-submit]";
pub const CLEAR: &str = "button[aria-label='Clear sentence']";

pub async fn choose_direction(driver: &WebDriver, index: usize) -> HarnessResult<()> {
    let expected = match index {
        0 => "en-zh",
        1 => "zh-en",
        _ => return Err(format!("Unsupported translation direction index: {index}").into()),
    };
    let switch = driver.query_single(DIRECTION).await?;
    if switch.attr("data-translation-direction").await?.as_deref() != Some(expected) {
        switch.click().await?;
    }
    driver
        .query_single(format!(
            "{DIRECTION}[data-translation-direction='{expected}']"
        ))
        .await?;
    Ok(())
}

pub async fn source_text(driver: &WebDriver) -> WebDriverResult<String> {
    Ok(driver
        .query_named(INPUT, "Translator - source text")
        .await?
        .prop("value")
        .await?
        .unwrap_or_default())
}
