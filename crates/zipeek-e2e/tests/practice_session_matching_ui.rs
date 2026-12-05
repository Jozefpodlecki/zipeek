use thirtyfour::prelude::*;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind};

async fn matching_session_is_focused_and_interactive(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='quick']").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-exercise][aria-pressed='true']")
            .await?
            .is_empty()
    );
    driver.click("[data-practice-exercise='matching']").await?;
    driver
        .query_single(
            "[data-practice-exercise='matching'][aria-pressed='true'] [data-exercise-selected]",
        )
        .await?;
    driver
        .click("[data-practice-exercise-stage='configure']")
        .await?;
    let audio = driver
        .query_single("[data-matching-hanzi-audio] input")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !audio.is_selected().await?,
        "Matching autoplay defaults to off"
    );
    audio.click().await?;
    driver
        .query_single("[data-matching-hanzi-audio] input:checked")
        .await?;
    driver
        .query_single("[data-matching-hanzi-audio] input")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-matching-hanzi-audio] input:not(:checked)")
        .await?;
    driver.click("[data-pair-count='2']").await?;
    driver
        .query_single("[data-pair-count='2'][aria-pressed='true']")
        .await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    driver
        .query_single("[data-component='practice-session-shell']")
        .await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-component='app-shell'], [data-component='navigation-drawer'], [data-app-footer], [data-component='app-header']").await?.is_empty());
    driver
        .query_single("[data-shell-mode='practice-session']")
        .await?;
    driver
        .query_single("[data-practice-theme-background] img")
        .await?;
    driver
        .query_single("[data-creature-progress] [role='progressbar'], [data-creature-progress] [role='status']")
        .await?;
    driver
        .query_single("[data-creature-progress] .practice-creature-underlay")
        .await?;
    let creature_loaded = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/practice_session_matching_ui_creature_loaded_01.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        creature_loaded,
        "Theme-specific creature must decode in the browser"
    );
    let orientation = driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/practice/practice_session_matching_ui_orientation_02.js"
            ),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        orientation,
        "Practice must keep creature progress above the exercise"
    );
    driver.query_single("[data-practice-exit] svg").await?;
    driver
        .query_single("[data-practice-exit][aria-label]")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-step-count]")
            .await?
            .is_empty()
    );
    driver
        .query_first("[data-matching-board] [aria-label='Prompts'] button")
        .await?;
    zipeek_e2e::page_objects::session::compact_workspace(driver).await?;
    let quiz = driver.query_single("[data-local-quiz]").await?;
    let first_column = quiz
        .find_all(By::Css("[aria-label='Prompts'] button"))
        .await?;
    let second_column = quiz
        .find_all(By::Css("[aria-label='Answers'] button"))
        .await?;
    zipeek_e2e::e2e_ensure_eq!(first_column.len(), 2);
    zipeek_e2e::e2e_ensure_eq!(second_column.len(), 2);
    driver
        .query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"][disabled]")
        .await?;
    driver.query_single("[data-matching-feedback]").await?;
    let rows_align = driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/practice/practice_session_matching_ui_rows_align_03.js"
            ),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(rows_align, "Matching columns must share row geometry");
    first_column[0].click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        first_column[0].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    driver.query_single("[data-matching-selection]").await?;
    zipeek_e2e::e2e_ensure!(
        first_column[0]
            .attr("class")
            .await?
            .is_some_and(|classes| classes.contains("matching-tile--selected"))
    );
    ctx.checkpoint("matching-selected-tile").await?;
    let mut expected_mistakes = 0_u32;
    let mut successful_pair = false;
    for answer in &second_column {
        answer.click().await?;
        if !driver
            .find_all_css("[data-matching-matched]")
            .await?
            .is_empty()
        {
            successful_pair = true;
            break;
        }
        expected_mistakes += 1;
        first_column[0].click().await?;
    }
    zipeek_e2e::e2e_ensure!(successful_pair);
    let progress = driver.query_single("[data-matching-progress]").await?;
    zipeek_e2e::e2e_ensure!(
        progress
            .prop("textContent")
            .await?
            .unwrap_or_default()
            .contains("1 of 2 pairs matched")
    );
    zipeek_e2e::e2e_ensure!(!quiz.text().await?.contains("mistakes"));
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-matching-matched] svg")
            .await?
            .is_empty()
    );
    driver
        .query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"][disabled]")
        .await?;
    let remaining_prompt = driver
        .query_single("[aria-label='Prompts'] button:not([disabled])")
        .await?;
    let remaining_answer = driver
        .query_single("[aria-label='Answers'] button:not([disabled])")
        .await?;
    remaining_prompt.click().await?;
    remaining_answer.click().await?;
    driver
        .query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"]:not([disabled])")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-local-quiz] h2")
            .await?
            .is_empty(),
        "Completing a matching round must not insert a heading above the board"
    );
    driver
        .query_single("a[href*='/practice']:not([href*='/session/'])")
        .await?;
    let play = driver
        .query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"]")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(play.text().await?, "");
    zipeek_e2e::e2e_ensure_eq!(
        play.attr("aria-label").await?.as_deref(),
        Some("Continue session")
    );
    ctx.checkpoint("matching-two-pair-session-ui").await?;
    ctx.viewport().viewport(390, 844, true).await?;
    zipeek_e2e::page_objects::session::compact_workspace(driver).await?;
    ctx.checkpoint("matching-mobile-completed").await?;
    play.click().await?;
    driver
        .query_single("[data-practice-exercise-frame][aria-label^='Exercise 2 of']")
        .await?;
    for position in 2..=5 {
        driver
            .query_single(format!(
                "[data-practice-exercise-frame][aria-label='Exercise {position} of 5']"
            ))
            .await?;
        driver.query_single("[data-matching-board]").await?;
        loop {
            let prompts = driver
                .find_all_css("[aria-label='Prompts'] button:not([disabled])")
                .await?;
            let Some(prompt) = prompts.first() else {
                break;
            };
            let answers = driver
                .find_all_css("[aria-label='Answers'] button:not([disabled])")
                .await?;
            for answer in answers {
                prompt.click().await?;
                answer.click().await?;
                if !prompt.is_enabled().await? {
                    break;
                }
                expected_mistakes += 1;
            }
        }
        driver
            .click("[data-practice-continue][data-exercise-kind=\"local-quiz\"]:not([disabled])")
            .await?;
    }
    let summary = driver.query_single("[data-practice-local-summary]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-completed]")
            .await?
            .text()
            .await?,
        "5"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-mistakes]")
            .await?
            .text()
            .await?,
        expected_mistakes.to_string()
    );
    zipeek_e2e::e2e_ensure_eq!(
        summary.attr("aria-label").await?.as_deref(),
        Some("Practice complete")
    );
    zipeek_e2e::e2e_ensure!(!summary.text().await?.contains("Practice complete!"));
    zipeek_e2e::e2e_ensure!(!summary.text().await?.contains("Session progress"));
    for (width, height) in [(1280, 720), (1366, 768), (390, 844)] {
        ctx.viewport().viewport(width, height, width < 640).await?;
        let fits = driver
            .execute(
                include_str!(
                    "../fixtures/browser_probes/practice/practice_session_matching_ui_fits_04.js"
                ),
                vec![],
            )
            .await?
            .convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(
            fits,
            "Completed summary and actions must fit the tested viewport"
        );
        ctx.checkpoint(&format!("session-results-{width}x{height}"))
            .await?;
    }
    let completed_url = driver.current_url().await?;
    driver
        .query_single("[data-practice-replay]:not([disabled])")
        .await?
        .click()
        .await?;
    driver.query_single("[data-matching-board]").await?;
    zipeek_e2e::e2e_ensure!(
        driver.current_url().await? != completed_url,
        "Replay must create a fresh session route"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[aria-label='Prompts'] button")
            .await?
            .len(),
        2
    );
    Ok(())
}

#[tokio::test]
async fn matching_session_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run(
            "matching_two_pair_session",
            matching_session_is_focused_and_interactive,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}

#[tokio::test]
async fn matching_session_interactions_pages() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Pages).await?;
    let result = harness
        .run(
            "matching_two_pair_session_pages",
            matching_session_is_focused_and_interactive,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
