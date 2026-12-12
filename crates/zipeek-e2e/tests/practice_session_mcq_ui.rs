use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::page_objects::session;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind};

async fn mcq_session_feedback(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='quick']").await?;
    driver
        .click("[data-practice-exercise='multiple-choice']")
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
        .query_single("[data-practice-theme-background] img")
        .await?;
    driver
        .query_single("[data-creature-progress] .practice-creature-illuminated")
        .await?;
    let image_decoded = driver
        .execute_async(
            include_str!(
                "../fixtures/browser_probes/practice/practice_session_mcq_ui_image_decoded_01.js"
            ),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        image_decoded,
        "Bundled creature illustration must decode in Chrome"
    );
    let animated_fill = driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/practice/practice_session_mcq_ui_animated_fill_02.js"
            ),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        animated_fill,
        "Theme creature requires a feathered Animato-driven reveal without a hard clip"
    );
    let no_rail_line = driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/practice/practice_session_mcq_ui_no_rail_line_03.js"
            ),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        no_rail_line,
        "Portrait and landscape creatures must not have an artificial center line"
    );
    let viewport_is_bounded = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/practice_session_mcq_ui_viewport_is_bounded_04.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        viewport_is_bounded,
        "Practice session must not introduce document-level vertical scrolling"
    );
    driver.query_single("[data-mcq-prompt]").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-local-quiz] h2")
            .await?
            .is_empty()
    );
    let theme_creature_matches = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/practice_session_mcq_ui_theme_creature_matches_05.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        theme_creature_matches,
        "Progress creature must match the active appearance preset"
    );
    session::compact_workspace(driver).await?;
    let creature_layout_is_correct = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/creature_progress_layout.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        creature_layout_is_correct,
        "Creature artwork must decode in the top progress layout with a left-to-right reveal"
    );
    let answers = driver
        .find_all_css("[data-mcq-exercise] [role='group'] button")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(answers.len(), 4);
    answers[0].click().await?;
    driver.query_single("[data-mcq-feedback]").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-mcq-exercise] [role='group'] button svg")
            .await?
            .is_empty()
    );
    driver.query_single("[data-mcq-correct]").await?;
    driver
        .query_single("[data-practice-continue][data-exercise-kind=\"local-quiz\"]")
        .await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-mcq-incorrect]").await?.len() <= 1);
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-step-count]")
            .await?
            .is_empty()
    );
    ctx.checkpoint("practice-mcq-feedback-and-dragon-progress")
        .await?;
    Ok(())
}

#[tokio::test]
async fn mcq_session_uses_typed_answer_feedback() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("practice_mcq_answer_feedback", mcq_session_feedback)
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
