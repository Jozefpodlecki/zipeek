use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    page_objects::{WebDriverActions, practice_config, session, type_exercise as typing},
};

async fn pinyin_candidates_and_numeric_entry(ctx: ScenarioContext) -> HarnessResult<()> {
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
        .click("[data-type-answer-options] [data-practice-choice='pinyin']")
        .await?;
    driver
        .query_single("[data-type-prompt-options] [data-practice-choice='hanzi']:checked")
        .await?;
    practice_config::set_checkbox(driver, practice_config::RETRY, true).await?;
    practice_config::set_checkbox(driver, "[data-practice-pinyin-hint]", true).await?;
    for _ in 0..2 {
        driver
            .click("[data-practice-continue]:not([disabled])")
            .await?;
    }
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    driver
        .query_single("[data-exercise='type'][data-answer-kind='pinyin']")
        .await?;
    let input = driver.query_single("[data-pinyin-input]").await?;
    let position = session::current_position(driver).await?;
    let aligned = driver.execute(
        "const button = document.querySelector('[data-exercise-check]'); return Math.abs(button.getBoundingClientRect().right - button.parentElement.getBoundingClientRect().right) < 2;",
        vec![],
    ).await?.convert::<bool>()?;
    e2e_ensure!(aligned, "Type submit must be right aligned");
    let expected = input
        .attr("placeholder")
        .await?
        .ok_or("Missing guided Pinyin answer")?;
    input.click().await?;
    input.send_keys("shang").await?;
    driver.query_single("[data-pinyin-suggestions]").await?;
    let unobstructed = driver
        .execute(
            "const input = document.querySelector('[data-pinyin-input]').getBoundingClientRect(); const list = document.querySelector('[data-pinyin-suggestions]').getBoundingClientRect(); const check = document.querySelector('[data-exercise-check]').getBoundingClientRect(); return list.top >= input.bottom - 1 && list.bottom <= check.top + 1;",
            vec![],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(
        unobstructed,
        "Pinyin suggestions must sit below the input and above the submit action"
    );
    let candidates = driver.find_all_css("[data-pinyin-candidate]").await?;
    let mut first_row = Vec::new();
    for candidate in candidates.iter().take(5) {
        first_row.push(candidate.text().await?);
    }
    e2e_ensure_eq!(first_row, vec!["shāng", "sháng", "shǎng", "shàng", "shang"]);
    input.send_keys("1di4").await?;
    typing::wait_value(driver, "shāng dì ").await?;
    typing::editing(driver, position).await?;
    e2e_ensure!(
        driver
            .find_all_css("[data-pinyin-suggestions]")
            .await?
            .is_empty()
    );
    input.send_keys(Key::Control + "a").await?;
    input.send_keys("di").await?;
    driver.query_single("[data-pinyin-suggestions]").await?;
    let candidates = driver.find_all_css("[data-pinyin-candidate]").await?;
    candidates[3].click().await?;
    typing::wait_value(driver, "dì ").await?;
    typing::editing(driver, position).await?;
    input.send_keys(Key::Control + "a").await?;
    input.send_keys("xyz").await?;
    driver.click(typing::CHECK).await?;
    driver.query_single("[data-practice-retry-notice]").await?;
    typing::wait_value(driver, "xyz").await?;
    input.click().await?;
    input.send_keys(Key::Control + "a").await?;
    input.send_keys(expected).await?;
    input.send_keys(Key::Enter).await?;
    driver
        .query_single(&format!(
            "{}[data-practice-feedback-verdict='correct']",
            typing::FEEDBACK
        ))
        .await?;
    driver
        .query_single("[data-vocabulary-answer-review] [data-listen]")
        .await?;
    let aligned = driver.execute(
        "const button = document.querySelector('[data-exercise-continue] [data-practice-continue]'); const surface = document.querySelector('[data-practice-exercise-surface]'); return Math.abs(button.getBoundingClientRect().right - (surface.getBoundingClientRect().right - parseFloat(getComputedStyle(surface).paddingRight) - parseFloat(getComputedStyle(surface).borderRightWidth))) < 2;",
        vec![],
    ).await?.convert::<bool>()?;
    e2e_ensure!(aligned, "Type continue must be right aligned");
    e2e_ensure_eq!(session::current_position(driver).await?, position);
    ctx.checkpoint("pinyin-autocomplete-and-retry").await
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run(
            "type-pinyin-autocomplete",
            pinyin_candidates_and_numeric_entry,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn type_pinyin_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn type_pinyin_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
