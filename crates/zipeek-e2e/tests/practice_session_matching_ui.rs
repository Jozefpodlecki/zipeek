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
        .query_single("[data-creature-progress] [role='progressbar']")
        .await?;
    driver
        .query_single("[data-creature-progress] .practice-creature-underlay")
        .await?;
    let creature_loaded = driver
        .execute_async(
            "const done = arguments[arguments.length - 1]; const image = document.querySelector('[data-creature-progress] .practice-creature-underlay'); if (!image) return done(false); image.decode().then(() => done(image.naturalWidth > 0)).catch(() => done(false));",
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        creature_loaded,
        "Theme-specific creature must decode in the browser"
    );
    let orientation = driver.execute("const theme = document.documentElement.getAttribute('data-theme-preset'); const expected = (theme === 'midnight' || theme === 'maple' || theme === 'lavender' || theme === 'ink') ? 'horizontal' : 'vertical'; return document.querySelector('[data-practice-progress-layout]')?.dataset.practiceProgressLayout === 'top' && document.querySelector('[data-creature-progress]')?.dataset.creatureOrientation === expected;", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        orientation,
        "Practice must keep creature progress above the exercise"
    );
    driver.query_single("[data-practice-leave] svg").await?;
    driver
        .query_single("[data-practice-leave] .sr-only")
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
    let rows_align = driver.execute("const groups = document.querySelectorAll('[data-matching-board] [role=group]'); if (groups.length !== 2) return false; const left = [...groups[0].children]; const right = [...groups[1].children]; return left.every((item, i) => { const a = item.getBoundingClientRect(), b = right[i].getBoundingClientRect(); return Math.abs(a.top-b.top) < 1 && Math.abs(a.height-b.height) < 1; });", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(rows_align, "Matching columns must share row geometry");
    first_column[0].click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        first_column[0].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    driver.query_single("[data-matching-selection]").await?;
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
    let play = driver.query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"]").await?;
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
    zipeek_e2e::e2e_ensure!(!summary.text().await?.contains("Practice complete"));
    zipeek_e2e::e2e_ensure!(!summary.text().await?.contains("Session progress"));
    for (width, height) in [(1280, 720), (1366, 768), (390, 844)] {
        ctx.viewport().viewport(width, height, width < 640).await?;
        let fits = driver.execute("const summary = document.querySelector('[data-practice-local-summary]'); const actions = summary?.querySelector('nav'); return !!actions && document.documentElement.scrollWidth <= innerWidth && document.documentElement.scrollHeight <= innerHeight && actions.getBoundingClientRect().bottom <= innerHeight;", vec![]).await?.convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(
            fits,
            "Completed summary and actions must fit the tested viewport"
        );
        ctx.checkpoint(&format!("session-results-{width}x{height}"))
            .await?;
    }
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
