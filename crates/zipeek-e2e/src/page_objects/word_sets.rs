use crate::page_objects::browser::saved_word_sets;

use crate::HarnessResult;
use crate::page_objects::WebDriverActions;
use thirtyfour::prelude::*;

const NAME: &str = "[data-new-word-set]";
const CREATE: &str = "[data-create-word-set]";
const SELECTED: &str = "[data-word-set-option][data-selected=true]";

pub async fn create(driver: &WebDriver, name: &str) -> HarnessResult<()> {
    driver
        .query(By::Css(
            "[data-open-create-word-set]:not(:disabled):not([inert] *)",
        ))
        .and_displayed()
        .single()
        .await?
        .click()
        .await?;
    let input = driver.query(By::Css(NAME)).and_displayed().single().await?;
    input.clear().await?;
    input.send_keys(name).await?;
    driver
        .query(By::Css(&format!("{CREATE}:not(:disabled)")))
        .and_displayed()
        .single()
        .await?
        .click()
        .await?;
    let selected = driver
        .query(By::Css(SELECTED))
        .with_text(thirtyfour::stringmatch::StringMatch::new(name).partial())
        .single()
        .await?;
    let id = selected
        .attr("data-word-set-option")
        .await?
        .ok_or("Created Word Set has no identity")?;
    driver.refresh().await?;
    let persisted = driver
        .query(By::Css(&format!("[data-word-set-option='{id}']")))
        .with_text(thirtyfour::stringmatch::StringMatch::new(name).partial())
        .single()
        .await?;
    persisted.click().await?;
    driver
        .query(By::Css(&format!(
            "[data-word-set-option='{id}'][data-selected='true']"
        )))
        .single()
        .await?;
    Ok(())
}

pub async fn selected_set_label(driver: &WebDriver) -> WebDriverResult<String> {
    driver
        .query_named(SELECTED, "Word Sets - selected set label")
        .await?
        .text()
        .await
}

pub async fn persisted_set_names(driver: &WebDriver) -> HarnessResult<Vec<String>> {
    let sets = saved_word_sets(driver).await?;
    sets.iter()
        .map(|set| {
            set.get("name")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "Saved Word Set is missing a name".into())
        })
        .collect()
}
