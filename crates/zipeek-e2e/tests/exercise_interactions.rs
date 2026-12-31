#[path = "suites/practice/word_mosaics.rs"]
mod word_mosaics_suite;

use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, exercises, practice_setup::*, selectors::practice},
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
    let clues = driver.find_all_css("[data-hunt-clue-meaning]").await?;
    zipeek_e2e::e2e_ensure!(
        !clues.is_empty(),
        "Target meanings must be available before discovery"
    );
    for clue in &clues {
        zipeek_e2e::e2e_ensure!(
            !clue.text().await?.trim().is_empty(),
            "Every target needs a visible meaning"
        );
    }
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-hunt-found-word]")
            .await?
            .is_empty(),
        "Unfound answers must remain concealed"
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
    let mut orders = Vec::new();
    for tile in &highlighted {
        let order = tile
            .attr("data-hunt-hint-order")
            .await?
            .ok_or("Hint order is missing")?
            .parse::<usize>()
            .map_err(|error| format!("Invalid hint order: {error}"))?;
        orders.push(order);
    }
    orders.sort_unstable();
    zipeek_e2e::e2e_ensure_eq!(
        orders,
        (1..=highlighted.len()).collect::<Vec<_>>(),
        "Hint order must be contiguous and unique"
    );
    driver
        .query_single("[data-hunt-hint-order='1']")
        .await?
        .click()
        .await?;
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
            .len()
            == highlighted.len()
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
    for order in 1..=highlighted.len() {
        driver
            .query_single(format!("[data-hunt-hint-order='{order}']"))
            .await?
            .click()
            .await?;
    }
    driver
        .query_single("[data-hunt-clue-found='true'] [data-hunt-found-word]")
        .await?;
    driver
        .query_single("[data-hunt-clue-found='true'] [data-hunt-word-audio]")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-hunt-clue-meaning]").await?.len(),
        clues.len(),
        "Discovering a word must retain all meaning clues"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-hunt-found-word]").await?.len(),
        1,
        "Following one ordered hint must discover exactly one word"
    );
    ctx.checkpoint("character-hunt-guided-word-found").await?;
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

async fn listening_requires_selected_vocabulary(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let setup = PracticeSetup::new(&ctx);
    setup.choose_only(ExerciseId::ListeningChoice).await?;
    setup.configure().await?;
    driver.click(practice::CONTINUE).await?;
    driver
        .query_single("[data-practice-step='vocabulary'][aria-current='step']")
        .await?;
    let available = driver
        .query_single("[data-material-count-value]")
        .await?
        .text()
        .await?
        .parse::<usize>()
        .map_err(|error| format!("Invalid eligible vocabulary count: {error}"))?;
    zipeek_e2e::e2e_ensure!(
        available >= 3,
        "Listening must first resolve a valid vocabulary pool"
    );
    let dictionary = driver.query_single("[data-vocabulary-dictionary]").await?;
    if dictionary.attr("aria-pressed").await?.as_deref() == Some("true") {
        dictionary.click().await?;
    }
    driver
        .query_single("[data-vocabulary-dictionary][aria-pressed='false']")
        .await?;
    driver.click(practice::CONTINUE).await?;
    driver
        .query_single("[data-practice-step='summary'][aria-current='step']")
        .await?;
    driver
        .query_single("[data-practice-start]:disabled")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-local-session]")
            .await?
            .is_empty(),
        "Empty vocabulary must not create a session"
    );
    ctx.checkpoint("listening-empty-vocabulary").await?;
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
            listening_requires_selected_vocabulary,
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
