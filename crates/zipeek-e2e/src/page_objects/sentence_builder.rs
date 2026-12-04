use crate::{HarnessResult, page_objects::WebDriverActions};
use std::collections::BTreeMap;
use thirtyfour::WebDriver;

pub const ROOT: &str = "[data-practice-sentence-builder]";

pub async fn answer(driver: &WebDriver) -> HarnessResult<Vec<String>> {
    let meaning = driver
        .query_single(&format!("{ROOT} [data-sentence-builder-prompt] p"))
        .await?
        .text()
        .await?;
    let answers: BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../fixtures/sentence-builder-answers.json"))
            .map_err(|error| format!("Invalid Sentence Builder test answers: {error}"))?;
    answers
        .get(&meaning)
        .cloned()
        .ok_or_else(|| format!("Unknown Sentence Builder test prompt: {meaning}").into())
}

pub async fn choose(driver: &WebDriver, words: &[String]) -> HarnessResult<()> {
    for word in words {
        let choices = driver
            .find_all_css(format!("{ROOT} button[aria-label^='Add ']:not([disabled])"))
            .await?;
        let mut matching = None;
        for choice in choices {
            if choice.attr("aria-label").await?.as_deref() == Some(format!("Add {word}").as_str()) {
                matching = Some(choice);
                break;
            }
        }
        matching
            .ok_or_else(|| format!("Sentence Builder has no available tile {word:?}"))?
            .click()
            .await?;
    }
    Ok(())
}

pub async fn choose_correct(driver: &WebDriver) -> HarnessResult<()> {
    choose(driver, &answer(driver).await?).await
}
