use crate::{HarnessResult, page_objects::WebDriverActions};
use std::time::{Duration, Instant};
use thirtyfour::WebDriver;

pub const PAGE: &str = "[data-generated-image]";
pub const ANSWERS: &str = "[data-generated-image] [data-image-answer-option]";
pub const CHECK: &str = "[data-generated-image] [data-practice-primary-action]";
pub const REGENERATE: &str = "[data-generated-image] [data-regenerate-image]";
pub const VERDICT: &str = "[data-generated-image] [data-practice-feedback]";

pub async fn ready(driver: &WebDriver) -> HarnessResult<()> {
    driver
        .query_first_named(
            format!("{ANSWERS}:not([disabled])"),
            "Picture vocabulary choices enabled after image load",
        )
        .await?;
    Ok(())
}

pub async fn regenerate(driver: &WebDriver) -> HarnessResult<()> {
    let selector = format!("{PAGE} img");
    let previous = driver.query_single(&selector).await?.attr("src").await?;
    driver.click(REGENERATE).await?;
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        for image in driver.find_all_css(&selector).await? {
            if image.attr("src").await? != previous {
                return ready(driver).await;
            }
        }
        if let Some(alert) = driver
            .find_all_css("[data-practice-generation-error] [role='alert']")
            .await?
            .first()
        {
            return Err(format!("Image regeneration failed: {}", alert.text().await?).into());
        }
        if Instant::now() >= deadline {
            return Err(
                "Picture regeneration did not produce a fresh image within 45 seconds".into(),
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

pub async fn all_options_disabled(driver: &WebDriver) -> HarnessResult<bool> {
    let choices = driver.find_all_css(ANSWERS).await?;
    if choices.is_empty() {
        return Err("Picture vocabulary has no answer options".into());
    }
    for choice in choices {
        if choice.is_enabled().await? {
            return Ok(false);
        }
    }
    Ok(true)
}
