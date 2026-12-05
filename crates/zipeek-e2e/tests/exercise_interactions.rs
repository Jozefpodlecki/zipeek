#[path = "suites/practice/word_mosaics.rs"]
mod word_mosaics_suite;

use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{
        WebDriverActions, exercises,
        practice_setup::{ExerciseId, PracticeSetup},
    },
};

async fn character_hunt_hint_progress(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    PracticeSetup::new(&ctx)
        .launch(ExerciseId::CharacterHunt, exercises::HUNT_SESSION)
        .await?;
    driver
        .query_single("[data-resumable-character-hunt]")
        .await?;
    let game = driver.element(exercises::HUNT_SESSION).await?;
    zipeek_e2e::e2e_ensure!(game.is_displayed().await?);
    let size = exercises::hunt_dimension(driver).await?;
    zipeek_e2e::e2e_ensure!(
        (2..=5).contains(&size),
        "Invalid hunt board dimension: {size}"
    );
    let hint = driver.element(exercises::HUNT_HINT).await?;
    zipeek_e2e::e2e_ensure!(
        hint.is_enabled().await?,
        "Initial Character Hunt should offer a hint"
    );
    hint.click().await?;
    driver.query_single("[data-hunt-hint-message]").await?;
    let highlighted = driver.find_all_css("[data-hunt-hinted='true']").await?;
    zipeek_e2e::e2e_ensure!(
        !highlighted.is_empty(),
        "Manual hint must highlight playable tiles"
    );
    highlighted[0].click().await?;
    driver
        .query_single("[data-hunt-tile][aria-pressed='true']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !hint.is_enabled().await?,
        "Hint must be disabled during selection"
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-hunt-hinted='true']")
            .await?
            .is_empty()
    );
    driver
        .query_single("[data-hunt-tile][aria-pressed='true']")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(hint.is_enabled().await?, "Deselecting restores hint access");
    hint.click().await?;
    driver.query_single("[data-hunt-progress-panel]").await?;
    ctx.checkpoint("character-hunt-hint").await?;
    Ok(())
}

async fn image_vocabulary_is_selectable_and_image_fixture_is_reachable(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='advanced']").await?;
    let tile = driver
        .query_single("[data-practice-exercise='image-vocabulary']")
        .await?;
    tile.click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-exercise='image-vocabulary']")
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("true"),
        "Picture Vocabulary must be selectable from the Practice setup"
    );
    ctx.configure_image_fixture().await?;
    ctx.assert_image_fixture_reachable().await?;
    ctx.assert_image_fixture_generates_image().await?;
    ctx.checkpoint("picture-vocabulary-image-server").await?;
    Ok(())
}

async fn listening_requires_sufficient_word_set(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice/listening").await?;
    let root = driver.element(exercises::LISTENING).await?;
    zipeek_e2e::e2e_ensure!(root.is_displayed().await?);
    let start = driver
        .query(By::XPath(
            "//section[@data-listening-choice]//button[@aria-label='Start listening']",
        ))
        .single()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !start.is_enabled().await?,
        "An empty browser has no playable listening Word Set"
    );
    zipeek_e2e::e2e_ensure!(root.text().await?.contains("Create a Word Set"));
    ctx.checkpoint("listening-empty-word-set").await?;
    Ok(())
}

#[tokio::test]
async fn exercise_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run("character-hunt-hint", character_hunt_hint_progress)
        .await?;
    harness
        .run(
            "picture-vocabulary-server-reachable",
            image_vocabulary_is_selectable_and_image_fixture_is_reachable,
        )
        .await?;
    harness
        .run(
            "listening-requires-vocabulary",
            listening_requires_sufficient_word_set,
        )
        .await?;
    harness
        .run(
            "word-mosaics-round-complete",
            word_mosaics_suite::complete_word_mosaics_round,
        )
        .await?;
    harness.finish().await
}
