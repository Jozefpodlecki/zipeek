use serde_json::{Value, json};
use thirtyfour::prelude::*;

use crate::{
    HarnessResult, ScenarioContext, e2e_ensure, e2e_ensure_eq,
    js_scripts::chinese_input,
    page_objects::{WebDriverActions, practice_config, session},
};

pub const ROOT: &str = "[data-exercise='type'][data-answer-kind='hanzi']";
pub const INPUT: &str = "[data-exercise='type'] [data-chinese-input]";
pub const WIDGET: &str = "[data-exercise='type'] [data-component='chinese-text-input']";
pub const CHECK: &str = "[data-exercise='type'] [data-exercise-check]";
pub const FEEDBACK: &str = "[data-exercise='type'] [data-practice-feedback]";
pub const CONTINUE: &str =
    "[data-exercise='type'] [data-exercise-continue] [data-practice-continue]";

pub async fn launch(ctx: &ScenarioContext, retry: bool) -> HarnessResult<String> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='advanced']").await?;
    for tile in driver.find_all_css("[data-practice-exercise]").await? {
        let target = tile.attr("data-practice-exercise").await?.as_deref() == Some("type");
        if (tile.attr("aria-pressed").await?.as_deref() == Some("true")) != target {
            tile.click().await?;
        }
    }
    driver.click(practice_config::CONFIGURE_EXERCISES).await?;
    practice_config::select_tab(driver, practice_config::TYPE_TAB).await?;
    driver
        .click("[data-type-answer-options] [data-practice-choice='hanzi']")
        .await?;
    driver
        .query_single("[data-type-prompt-options] [data-practice-choice='english-meaning']:checked")
        .await?;
    practice_config::set_checkbox(driver, practice_config::RETRY, retry).await?;
    practice_config::set_checkbox(driver, "[data-practice-pinyin-hint]", true).await?;
    for _ in 0..2 {
        driver
            .click("[data-practice-continue]:not([disabled])")
            .await?;
    }
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    driver.query_single(ROOT).await?;
    driver
        .query_single(&format!("{WIDGET}[data-mode='hanzi'][data-state='ready']"))
        .await?;
    let input = driver.query_single(INPUT).await?;
    e2e_ensure_eq!(input.attr("lang").await?.as_deref(), Some("zh-CN"));
    e2e_ensure_eq!(
        input.attr("aria-label").await?.as_deref(),
        Some("Hanzi characters")
    );
    let expected = input
        .attr("placeholder")
        .await?
        .ok_or("Missing guided Hanzi answer")?;
    e2e_ensure!(
        expected.chars().any(|character| !character.is_ascii()),
        "The guided answer must contain Hanzi: {expected}"
    );
    wait_value(driver, "").await?;
    driver.query_single(&format!("{CHECK}:disabled")).await?;
    Ok(expected)
}

pub async fn wait_value(driver: &WebDriver, expected: &str) -> HarnessResult<()> {
    let matches = driver
        .execute_async(
            chinese_input::WAIT_FOR_VALUE,
            vec![INPUT.into(), expected.into()],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(matches, "Chinese input did not settle to {expected:?}");
    Ok(())
}

pub async fn editing(driver: &WebDriver, position: usize) -> HarnessResult<()> {
    e2e_ensure!(
        driver.find_all_css(FEEDBACK).await?.is_empty(),
        "An unsubmitted Hanzi answer must not be graded"
    );
    e2e_ensure!(
        driver.find_all_css(CONTINUE).await?.is_empty(),
        "An unsubmitted answer must not offer Continue"
    );
    e2e_ensure_eq!(session::current_position(driver).await?, position);
    Ok(())
}

pub async fn has_focus(driver: &WebDriver, selector: &str) -> HarnessResult<()> {
    let focused = driver
        .execute(chinese_input::INPUT_HAS_FOCUS, vec![selector.into()])
        .await?
        .convert::<bool>()?;
    e2e_ensure!(focused, "Keyboard focus did not reach {selector}");
    Ok(())
}

pub async fn review_and_advance(
    driver: &WebDriver,
    position: usize,
    attempts: u16,
    mistakes: u16,
) -> HarnessResult<Value> {
    driver
        .query_single(&format!(
            "{FEEDBACK}[data-practice-feedback-verdict='correct']"
        ))
        .await?;
    driver.query_single(&format!("{INPUT}:disabled")).await?;
    e2e_ensure_eq!(session::current_position(driver).await?, position);
    driver.click(CONTINUE).await?;
    driver
        .query_single(&format!("{INPUT}:not(:disabled)"))
        .await?;
    wait_value(driver, "").await?;
    driver.query_single(&format!("{CHECK}:disabled")).await?;
    editing(driver, position + 1).await?;
    let outcome = driver
        .execute(chinese_input::COMPLETED_OUTCOME, vec![])
        .await?
        .convert::<Value>()?;
    let assessment = &outcome["assessed"];
    e2e_ensure_eq!(assessment["attempts"].as_u64(), Some(u64::from(attempts)));
    e2e_ensure_eq!(assessment["mistakes"].as_u64(), Some(u64::from(mistakes)));
    e2e_ensure_eq!(assessment["assisted"].as_bool(), Some(true));
    e2e_ensure_eq!(assessment["verdict"].as_str(), Some("partially_correct"));
    e2e_ensure_eq!(
        assessment["item_evidence"][0]["capability"].as_str(),
        Some("hanzi_typing")
    );
    Ok(outcome)
}

pub async fn compose(driver: &WebDriver, text: &str) -> HarnessResult<()> {
    driver.cdp().send_raw("Input.imeSetComposition", json!({
        "text": text, "selectionStart": text.encode_utf16().count(), "selectionEnd": text.encode_utf16().count()
    })).await?;
    Ok(())
}

pub async fn commit_composition(driver: &WebDriver, text: &str) -> HarnessResult<()> {
    driver
        .cdp()
        .send_raw("Input.insertText", json!({"text": text}))
        .await?;
    Ok(())
}
