use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, audio_probes, practice_config, sentence_builder},
};

async fn launch(ctx: &ScenarioContext, automatic: bool, retry: bool) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='advanced']").await?;
    for tile in driver.find_all_css("[data-practice-exercise]").await? {
        let target =
            tile.attr("data-practice-exercise").await?.as_deref() == Some("sentence-builder");
        if (tile.attr("aria-pressed").await?.as_deref() == Some("true")) != target {
            tile.click().await?;
        }
    }
    driver
        .click("[data-practice-exercise-stage='configure']")
        .await?;
    practice_config::set_checkbox(
        driver,
        "[data-sentence-builder-settings] [data-practice-auto-check]",
        automatic,
    )
    .await?;
    practice_config::set_checkbox(
        driver,
        "[data-sentence-builder-settings] [data-practice-retry-incorrect]",
        retry,
    )
    .await?;
    practice_config::set_checkbox(driver, "[data-practice-option='builder-tile-audio']", automatic).await?;
    practice_config::set_checkbox(driver, "[data-practice-option='builder-sentence-audio']", retry).await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver.query_single("[data-practice-authored-material]").await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-practice-sentence-source], [data-practice-grammar-material], [data-component='practice-vocabulary-source']").await?.is_empty());
    driver.query_single("[data-practice-builder-material] [data-builder-material-mode='built-in'][aria-pressed='true']").await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    driver.query_single(sentence_builder::ROOT).await?;
    Ok(())
}

async fn selection(driver: &WebDriver) -> HarnessResult<Vec<String>> {
    let mut words = Vec::new();
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-sentence-builder-selection] [data-tile-move-left], [data-sentence-builder-selection] [data-tile-move-right]").await?.is_empty());
    for tile in driver
        .find_all_css("[data-sentence-builder-selection] button[aria-label^='Remove ']")
        .await?
    {
        words.push(tile.text().await?);
    }
    Ok(words)
}

async fn drag(driver: &WebDriver, source: &str, target: &str) -> HarnessResult<()> {
    let source = driver.query_first(source).await?;
    let source = if source.attr("data-sort-item").await?.is_some() {
        source
    } else {
        source.find(By::Css("button[data-sort-item]")).await?
    };
    let destination = driver.query_first(target).await?;
    let rect = destination.rect().await?;
    let (x, y) = if target.ends_with("selection]") {
        (
            (rect.width / 2.0 - 12.0) as i64,
            (rect.height / 2.0 - 12.0) as i64,
        )
    } else {
        (-(rect.width / 4.0) as i64, 0)
    };
    driver
        .action_chain()
        .click_and_hold_element(&source)
        .move_to_element_with_offset(&destination, x, y)
        .release()
        .perform()
        .await?;
    Ok(())
}

async fn grade(driver: &WebDriver, automatic: bool) -> HarnessResult<()> {
    if !automatic {
        driver
            .click("[data-sentence-builder-check]:not([disabled])")
            .await?;
    }
    driver
        .query_single("[data-practice-sentence-builder] [data-practice-feedback]")
        .await?;
    Ok(())
}

async fn session_position(driver: &WebDriver) -> HarnessResult<usize> {
    let value = driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/translation/sentence_builder_state_value_02.js"
            ),
            vec![],
        )
        .await?
        .convert::<usize>()?;
    Ok(value)
}

async fn advance_once(driver: &WebDriver) -> HarnessResult<()> {
    let current = session_position(driver).await?;
    driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/translation/sentence_builder_state_current_03.js"
            ),
            vec![],
        )
        .await?;
    driver
        .query_single("[data-sentence-builder-selection]:not(:has(button))")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(session_position(driver).await?, current + 1);
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css(
                "[data-practice-sentence-builder] [data-practice-feedback]"
            ))
            .not_exists()
            .await?
    );
    Ok(())
}

async fn interactions(ctx: ScenarioContext, automatic: bool, retry: bool) -> HarnessResult<()> {
    let driver = &ctx.driver;
    launch(&ctx, automatic, retry).await?;
    let root = driver.query_single(sentence_builder::ROOT).await?;
    zipeek_e2e::e2e_ensure_eq!(
        root.attr("data-auto-check").await?.as_deref(),
        Some(if automatic { "true" } else { "false" })
    );
    zipeek_e2e::e2e_ensure_eq!(
        root.attr("data-retry-incorrect").await?.as_deref(),
        Some(if retry { "true" } else { "false" })
    );
    let initial_plays = audio_probes::mandarin_speaks(&audio_probes::speech_events(driver).await?).len();
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-practice-sentence-builder] button[aria-label='Play correct sentence']").await?.is_empty());
    drag(
        driver,
        "[data-practice-sentence-builder] button[aria-label^='Add ']:not([disabled])",
        "[data-sentence-builder-selection]",
    )
    .await?;
    driver
        .query_single("[data-sentence-builder-selection] button[aria-label^='Remove ']")
        .await?;
    drag(
        driver,
        "[data-practice-sentence-builder] button[aria-label^='Add ']:not([disabled])",
        "[data-sentence-builder-selection] > div",
    )
    .await?;
    driver
        .query_single("[data-sentence-builder-selection] > div:nth-child(2)")
        .await?;
    let before = selection(driver).await?;
    let placement_plays = audio_probes::mandarin_speaks(&audio_probes::speech_events(driver).await?).len();
    zipeek_e2e::e2e_ensure_eq!(placement_plays - initial_plays, if automatic { 2 } else { 0 });
    driver.query_first("[data-sentence-builder-selection] button[data-answer-tile]:not([disabled])").await?.send_keys(Key::Right).await?;
    let mut reversed = before.clone();
    reversed.reverse();
    zipeek_e2e::e2e_ensure_eq!(selection(driver).await?, reversed);
    drag(
        driver,
        "[data-sentence-builder-selection] > div",
        "[data-sentence-builder-selection]",
    )
    .await?;
    zipeek_e2e::e2e_ensure_eq!(selection(driver).await?, before);
    zipeek_e2e::e2e_ensure_eq!(audio_probes::mandarin_speaks(&audio_probes::speech_events(driver).await?).len(), placement_plays);
    driver
        .click("[data-practice-sentence-builder] button[aria-label='Undo']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(selection(driver).await?.len(), 1);
    driver
        .click("[data-practice-sentence-builder] button[aria-label='Clear answer']")
        .await?;
    let mut wrong = sentence_builder::answer(driver).await?;
    wrong.reverse();
    sentence_builder::choose(driver, &wrong).await?;
    grade(driver, automatic).await?;
    if retry {
        driver
            .query_with_text(
                "[data-practice-sentence-builder] [data-practice-feedback]",
                "Try another order",
            )
            .await?;
        zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-practice-sentence-builder] button[aria-label='Play correct sentence']").await?.is_empty());
        zipeek_e2e::e2e_ensure!(
            driver
                .find_all_css("[data-practice-continue][data-exercise-kind=\"sentence-builder\"]")
                .await?
                .is_empty()
        );
        driver
            .click("[data-practice-sentence-builder] button[aria-label='Try again']")
            .await?;
        zipeek_e2e::e2e_ensure!(
            driver
                .query(By::Css(
                    "[data-practice-sentence-builder] [data-practice-feedback]"
                ))
                .not_exists()
                .await?
        );
        zipeek_e2e::e2e_ensure_eq!(selection(driver).await?, wrong);
        driver
            .click("[data-practice-sentence-builder] button[aria-label='Clear answer']")
            .await?;
        sentence_builder::choose_correct(driver).await?;
        grade(driver, automatic).await?;
        driver
            .query_with_text(
                "[data-practice-sentence-builder] [data-practice-feedback]",
                "Correct",
            )
            .await?;
    }
    let sentence_audio = "[data-practice-sentence-builder] button[aria-label='Play correct sentence']";
    if retry {
        let expected = sentence_builder::answer(driver).await?.concat();
        driver.click(sentence_audio).await?;
        let events = audio_probes::speech_events(driver).await?;
        zipeek_e2e::e2e_ensure_eq!(audio_probes::mandarin_speaks(&events).last().copied(), Some(expected.as_str()));
    } else {
        zipeek_e2e::e2e_ensure!(driver.find_all_css(sentence_audio).await?.is_empty());
    }
    let checked = selection(driver).await?;
    drag(
        driver,
        "[data-practice-sentence-builder] button[aria-label^='Add ']",
        "[data-sentence-builder-selection]",
    )
    .await?;
    drag(
        driver,
        "[data-sentence-builder-selection] > div",
        "[data-sentence-builder-selection] > div:last-child",
    )
    .await?;
    zipeek_e2e::e2e_ensure_eq!(selection(driver).await?, checked);
    ctx.checkpoint("sentence-builder-locked-feedback").await?;
    advance_once(driver).await?;
    driver.refresh().await?;
    let resumed = driver.query_single(sentence_builder::ROOT).await?;
    zipeek_e2e::e2e_ensure_eq!(
        resumed.attr("data-auto-check").await?.as_deref(),
        Some(if automatic { "true" } else { "false" })
    );
    zipeek_e2e::e2e_ensure_eq!(
        resumed.attr("data-retry-incorrect").await?.as_deref(),
        Some(if retry { "true" } else { "false" })
    );
    sentence_builder::choose_correct(driver).await?;
    grade(driver, automatic).await?;
    driver
        .query_with_text(
            "[data-practice-sentence-builder] [data-practice-feedback]",
            "Correct",
        )
        .await?;
    ctx.checkpoint("sentence-builder-resumed-options").await?;
    Ok(())
}

async fn run_suite(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    for automatic in [false, true] {
        for retry in [false, true] {
            harness
                .run(
                    &format!("sentence-builder-auto-{automatic}-retry-{retry}"),
                    move |ctx| interactions(ctx, automatic, retry),
                )
                .await?;
        }
    }
    harness.finish().await
}

#[tokio::test]
async fn sentence_builder_at_root() -> HarnessResult<()> {
    run_suite(SuiteKind::Root).await
}

#[tokio::test]
async fn sentence_builder_at_pages_base() -> HarnessResult<()> {
    run_suite(SuiteKind::Pages).await
}
