use serde_json::{Value, json};
use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    js_scripts::chinese_input,
    page_objects::{WebDriverActions, browser, session, type_exercise as typing},
};

const INPUT: &str = "#write-hanzi-search";
const WORDS: &str = "#write-hanzi-suggestions [data-word-id]";

async fn studio(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/hanzi-studio").await?;
    ctx.driver
        .query_single("[data-vocabulary-source='search'][aria-pressed='true']")
        .await?;
    ctx.driver.query_single(INPUT).await?;
    Ok(())
}

async fn search(driver: &WebDriver, text: &str) -> HarnessResult<()> {
    let input = driver.query_single(INPUT).await?;
    input.click().await?;
    driver
        .action_chain()
        .key_down(Key::Control)
        .send_keys("a")
        .key_up(Key::Control)
        .send_keys(Key::Backspace)
        .perform()
        .await?;
    input.send_keys(text).await?;
    Ok(())
}

async fn completions_and_query_errors(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    studio(&ctx).await?;
    e2e_ensure_eq!(
        driver.query_single(INPUT).await?.tag_name().await?,
        "textarea"
    );
    e2e_ensure!(
        driver
            .find_all_css("[data-ui='dropdown-popup']:popover-open")
            .await?
            .is_empty()
    );
    driver.query_single(INPUT).await?.click().await?;
    e2e_ensure!(
        driver
            .find_all_css("[data-ui='dropdown-popup']:popover-open")
            .await?
            .is_empty()
    );
    driver.click("button[aria-label='Search filters']").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='contains:']")
        .await?;
    driver
        .query_single(INPUT)
        .await?
        .send_keys(Key::Escape)
        .await?;
    driver
        .query_single("#write-hanzi-search[aria-expanded='false']")
        .await?;
    search(driver, "history:mis").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='history:mistakes']")
        .await?;
    driver
        .query_single(INPUT)
        .await?
        .send_keys(Key::Down)
        .await?;
    driver
        .query_single("#write-hanzi-search[aria-expanded='true'][aria-activedescendant]")
        .await?;
    driver
        .query_single(INPUT)
        .await?
        .send_keys(Key::Enter)
        .await?;
    driver
        .query_with_text(
            "[data-component='inline-error'] p",
            "Enable Practice history saving in Settings to search saved mistakes.",
        )
        .await?;
    e2e_ensure!(
        driver.find_all_css(WORDS).await?.is_empty(),
        "Disabled history must not display dictionary fallback results"
    );
    search(driver, "exercise:mat").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='exercise:matching']")
        .await?
        .click()
        .await?;
    let query = driver
        .execute(
            "return document.querySelector('#write-hanzi-search').value;",
            vec![],
        )
        .await?
        .convert::<String>()?;
    e2e_ensure_eq!(query, "history:mistakes exercise:matching ");
    search(driver, "history:mistakes exercise:mat since:7d").await?;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/studio/move_query_caret.js"),
            vec!["mat".into()],
        )
        .await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='exercise:matching']")
        .await?
        .click()
        .await?;
    let edited = driver
        .query_single(INPUT)
        .await?
        .prop("value")
        .await?
        .unwrap_or_default();
    e2e_ensure_eq!(
        edited.split_whitespace().collect::<Vec<_>>().join(" "),
        "history:mistakes exercise:matching since:7d"
    );
    search(driver, "sort:old").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='sort:oldest']")
        .await?
        .click()
        .await?;
    e2e_ensure_eq!(
        driver
            .query_single(INPUT)
            .await?
            .prop("value")
            .await?
            .unwrap_or_default(),
        "history:mistakes sort:oldest "
    );
    search(driver, "events:failed-character").await?;
    driver
        .query_with_text(
            "[data-component='inline-error'] p",
            "Unknown search field: events. Available fields: contains, history, exercise, since, sort.",
        )
        .await?;
    search(driver, "history:mistakes since:0d").await?;
    driver
        .query_with_text(
            "[data-component='inline-error'] p",
            "Use since:7d, or another whole number from 1 to 3650 days.",
        )
        .await?;
    search(driver, "\u{5b66}").await?;
    driver.query_first(WORDS).await?;
    e2e_ensure!(
        driver
            .find_all_css("[data-component='inline-error']")
            .await?
            .is_empty()
    );
    let geometry = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/studio/editor_geometry.js"),
            vec![],
        )
        .await?
        .convert::<Value>()?;
    e2e_ensure_eq!(geometry["pageOverflow"].as_bool(), Some(false));
    ctx.checkpoint("studio-query-completion-and-errors").await
}

async fn saved_word_mistake_survives_reload_and_respects_exercise_filters(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    browser::set_preference(driver, "learning_history_enabled", json!(true)).await?;
    driver.refresh().await?;
    let expected = typing::launch(&ctx, false).await?;
    let before = session::current_position(driver).await?;
    driver
        .query_single(typing::INPUT)
        .await?
        .send_keys(format!("{expected}\u{9519}"))
        .await?;
    driver.click(typing::CHECK).await?;
    driver
        .query_single(format!(
            "{}[data-practice-feedback-verdict='incorrect']",
            typing::FEEDBACK
        ))
        .await?;
    driver.click(typing::CONTINUE).await?;
    driver
        .query_single("[data-practice-exercise-frame][aria-label='Exercise 2 of 5']")
        .await?;
    driver.query_single(typing::INPUT).await?;
    e2e_ensure_eq!(session::current_position(driver).await?, before + 1);
    let outcome = driver
        .execute(chinese_input::COMPLETED_OUTCOME, vec![])
        .await?
        .convert::<Value>()?;
    let word = outcome["assessed"]["item_evidence"][0]["item"]["identity"]
        .as_i64()
        .ok_or("Missing committed vocabulary identity")?;
    e2e_ensure!(word > 0);
    e2e_ensure!(
        outcome["assessed"]["item_evidence"][0]["mistakes"]
            .as_u64()
            .is_some_and(|count| count > 0)
    );
    for position in 1..5 {
        let input = driver
            .query(By::Css(&format!(
                "[data-practice-exercise-transition][data-state='ready'] {}:not(:disabled)",
                typing::INPUT
            )))
            .and_displayed()
            .single()
            .await?;
        let answer = input
            .attr("placeholder")
            .await?
            .ok_or("Missing guided answer")?;
        input.send_keys(answer).await?;
        driver
            .query(By::Css(&format!("{}:not(:disabled)", typing::CHECK)))
            .and_displayed()
            .single()
            .await?
            .click()
            .await?;
        driver
            .query(By::Css(typing::FEEDBACK))
            .and_displayed()
            .single()
            .await?;
        driver
            .query(By::Css(typing::CONTINUE))
            .and_displayed()
            .single()
            .await?
            .click()
            .await?;
        if position < 4 {
            driver
                .query_single(format!(
                    "[data-practice-exercise-frame][aria-label='Exercise {} of 5']",
                    position + 2
                ))
                .await?;
            driver.query_single(typing::INPUT).await?;
            e2e_ensure_eq!(session::current_position(driver).await?, position + 1);
        }
    }
    driver.query_single("[data-practice-local-summary]").await?;
    driver
        .query_single("[data-practice-replay]:not([disabled])")
        .await?;
    studio(&ctx).await?;
    search(driver, "history:mistakes exercise:type since:7d").await?;
    let selector = format!("#write-hanzi-suggestions [data-word-id='{word}']");
    driver.query_single(&selector).await?;
    driver.query_single(INPUT).await?.send_keys(" ").await?;
    driver
        .query_single("[data-component='write-hanzi-page']:not([data-state='loading'])")
        .await?;
    driver.query_single(&selector).await?;
    driver.query_single(INPUT).await?.send_keys("x").await?;
    driver
        .query_single(INPUT)
        .await?
        .send_keys(Key::Backspace)
        .await?;
    driver.query_single(&selector).await?;
    ctx.checkpoint("studio-finds-saved-word-mistake").await?;
    driver.refresh().await?;
    driver.query_single(INPUT).await?;
    search(driver, "history:mistakes exercise:type since:7d").await?;
    driver.query_single(&selector).await?;
    search(driver, "history:mistakes exercise:matching since:7d").await?;
    driver
        .query_with_text(
            "[data-component='write-hanzi-vocabulary-source'] p[role='status']",
            "No saved mistakes match these filters.",
        )
        .await?;
    e2e_ensure!(
        driver.find_all_css(WORDS).await?.is_empty(),
        "A typing mistake must not be relabelled as a Matching mistake"
    );
    search(
        driver,
        &format!("history:mistakes exercise:type since:1d sort:oldest {expected}"),
    )
    .await?;
    driver.query_single(&selector).await?.click().await?;
    driver
        .query_single("[data-write-hanzi-selectable-header]")
        .await?;
    ctx.checkpoint("studio-history-filter-and-writing-selection")
        .await?;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
            vec!["expire".into()],
        )
        .await?;
    driver
        .click("button[aria-label='Refresh search']:not(:disabled)")
        .await?;
    driver
        .query_with_text(
            "[data-component='write-hanzi-vocabulary-source'] p[role='status']",
            "No saved mistakes match these filters.",
        )
        .await?;
    driver
        .query_single("[data-write-hanzi-selectable-header]")
        .await?;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
            vec!["notify".into()],
        )
        .await?;
    driver.query_single(&selector).await?;
    driver
        .query_single("[data-write-hanzi-selectable-header]")
        .await?;
    e2e_ensure!(
        driver
            .query_single(INPUT)
            .await?
            .prop("value")
            .await?
            .unwrap_or_default()
            .contains("sort:oldest")
    );
    e2e_ensure_eq!(
        driver
            .execute(
                include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
                vec!["cleanup".into()]
            )
            .await?
            .convert::<u64>()?,
        0
    );
    driver
        .execute(
            include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
            vec!["watch".into()],
        )
        .await?;
    driver
        .click("button[aria-label='Refresh search']:not(:disabled)")
        .await?;
    driver
        .query_single("[aria-label='Available Chinese words'][aria-busy='false']")
        .await?;
    e2e_ensure!(
        driver
            .execute(
                include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
                vec!["verify".into()]
            )
            .await?
            .convert::<bool>()?,
        "A refresh must preserve existing result DOM nodes"
    );
    e2e_ensure!(
        driver
            .find_all_css("[data-history-search-more]")
            .await?
            .is_empty()
    );
    ctx.checkpoint("studio-refresh-and-committed-change-notification")
        .await?;
    ctx.open_route("/settings?section=learning").await?;
    driver.click("[data-learning-settings-tab='data']").await?;
    driver
        .query_single("[data-history-retention-settings]")
        .await?;
    driver
        .query_with_text("[data-history-retention-settings] button", "5 minutes")
        .await?
        .click()
        .await?;
    driver
        .query_single(
            "[data-history-retention-settings] button[aria-pressed='true']:not(:disabled)",
        )
        .await?;
    driver
        .click("[data-history-retention-settings] input[aria-label='Automatic history cleanup']")
        .await?;
    driver.query_single("[data-history-retention-settings] input[aria-label='Automatic history cleanup']:checked:not(:disabled)").await?;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/studio/history_refresh.js"),
            vec!["expire".into()],
        )
        .await?;
    studio(&ctx).await?;
    search(driver, "history:mistakes exercise:type").await?;
    driver.query_single(&selector).await?;
    e2e_ensure!(
        driver
            .execute_async(
                include_str!("../fixtures/browser_probes/studio/wait_history_cleanup.js"),
                vec![selector.clone().into()]
            )
            .await?
            .convert::<bool>()?,
        "The actual background cleanup must invalidate saved mistake results"
    );
    driver
        .execute("Date.now = studioHistoryRefresh.clock;", vec![])
        .await?;
    driver.refresh().await?;
    driver.query_single(INPUT).await?;
    search(driver, "history:mistakes exercise:type").await?;
    driver
        .query_with_text(
            "[data-component='write-hanzi-vocabulary-source'] p[role='status']",
            "No saved mistakes match these filters.",
        )
        .await?;
    ctx.checkpoint("studio-background-history-cleanup-is-durable")
        .await
}

async fn editor_layout_and_character_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    studio(&ctx).await?;
    search(driver, "contains:\"cost of living\"").await?;
    driver.query_first(WORDS).await?;
    ctx.viewport().viewport(390, 844, true).await?;
    search(driver, "history:mistakes exercise:matching since:3650d contains:\"a long phrase to verify that all the filters wrap in the query editor\"").await?;
    let geometry = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/studio/editor_geometry.js"),
            vec![],
        )
        .await?
        .convert::<Value>()?;
    e2e_ensure_eq!(geometry["wrapped"].as_bool(), Some(true));
    e2e_ensure_eq!(geometry["overflow"].as_bool(), Some(false));
    ctx.checkpoint("studio-wrapping-query-editor").await?;
    ctx.viewport().viewport(1400, 1000, false).await?;
    search(driver, "contains:\u{5929}\u{5730}").await?;
    driver.query_first(WORDS).await?.click().await?;
    driver
        .query_single("[data-write-hanzi-character-navigation] canvas")
        .await?;
    for (width, height) in [(1400, 1000), (390, 844)] {
        ctx.viewport().viewport(width, height, width < 768).await?;
        let geometry = driver
            .execute_async(
                include_str!("../fixtures/browser_probes/studio/navigation_geometry.js"),
                vec![],
            )
            .await?
            .convert::<Value>()?;
        e2e_ensure_eq!(geometry["contained"].as_bool(), Some(true));
        e2e_ensure_eq!(geometry["fullHeight"].as_bool(), Some(true));
        e2e_ensure_eq!(geometry["overflow"].as_bool(), Some(false));
        ctx.checkpoint(&format!("studio-contained-navigation-{width}"))
            .await?;
    }
    driver.click("button[aria-label='Next character']").await?;
    driver
        .query_single(
            "[data-write-hanzi-character-navigation] button[aria-label='Next character']:disabled",
        )
        .await?;
    driver.query_single("[data-write-hanzi-character-navigation] button[aria-label='Previous character']:not(:disabled)").await?;
    Ok(())
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    let completions = harness
        .run("studio-query-completions", completions_and_query_errors)
        .await;
    let saved = harness
        .run(
            "studio-saved-mistakes",
            saved_word_mistake_survives_reload_and_respects_exercise_filters,
        )
        .await;
    let layout = harness
        .run(
            "studio-editor-layout",
            editor_layout_and_character_navigation,
        )
        .await;
    let cleanup = harness.finish().await;
    completions.and(saved).and(layout).and(cleanup)
}

#[tokio::test]
async fn studio_search_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn studio_search_pages() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
