use zipeek_e2e::page_objects::{
    WebDriverActions,
    practice_setup::{ExerciseId, PracticeSetup},
    selectors::word_mosaics as mosaic,
    session,
};
use zipeek_e2e::{HarnessResult, ScenarioContext};

pub async fn complete_word_mosaics_round(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    PracticeSetup::new(&ctx)
        .launch(ExerciseId::WordMosaics, mosaic::ROOT)
        .await?;
    let before = session::current_position(driver).await?;
    driver.element(mosaic::ROOT).await?;
    let tiles = driver.elements(mosaic::TILE).await?;
    zipeek_e2e::e2e_ensure_eq!(tiles.len(), 16, "Word Mosaics should show eight pairs");

    ctx.checkpoint("word-mosaics-initial").await?;
    driver.click(&mosaic::tile(0, false)).await?;
    driver
        .query_single(format!("{}[aria-pressed='true']", mosaic::tile(0, false)))
        .await?;
    ctx.checkpoint("word-mosaics-first-selection").await?;
    driver.click(&mosaic::tile(1, true)).await?;
    ctx.checkpoint("word-mosaics-incorrect-pair").await?;
    let feedback = driver.element(mosaic::FEEDBACK).await?;
    zipeek_e2e::e2e_ensure!(
        feedback.text().await?.contains("Not a match"),
        "Mismatched tiles must provide feedback"
    );
    zipeek_e2e::e2e_ensure!(
        driver.elements(mosaic::CONTINUE).await?.is_empty(),
        "Continue must remain hidden before completing all pairs"
    );

    zipeek_e2e::e2e_ensure_eq!(
        driver
            .elements("[data-mosaic-tile][aria-pressed='true']")
            .await?
            .len(),
        0,
        "An incorrect pair must clear selection"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.elements("[data-mosaic-tile]:disabled").await?.len(),
        0,
        "An incorrect pair must not remove choices"
    );
    for pair in 0..8 {
        for meaning in [false, true] {
            driver.click(&mosaic::tile(pair, meaning)).await?;
        }
        if pair == 0 {
            ctx.checkpoint("word-mosaics-first-correct-pair").await?;
        }
        let disabled = driver.elements(&mosaic::matched_tiles(pair)).await?;
        zipeek_e2e::e2e_ensure_eq!(disabled.len(), 2, "Matched pair {pair} must be disabled");
    }

    zipeek_e2e::e2e_ensure!(
        driver
            .element(mosaic::PROGRESS)
            .await?
            .text()
            .await?
            .contains("8 of 8 pairs matched")
    );
    driver.click(mosaic::CONTINUE).await?;
    driver
        .query_with_text(mosaic::PROGRESS, "0 of 8 pairs matched")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        session::current_position(driver).await?,
        before + 1,
        "Completion must advance the saved session exactly once"
    );
    ctx.checkpoint("word-mosaics-round-complete").await?;
    Ok(())
}
