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

    driver.element("[data-mosaic-inspector]").await?;
    driver.click(&mosaic::tile(0, true)).await?;
    driver.click(&mosaic::tile(1, true)).await?;
    driver
        .query_single(format!("{}[aria-pressed='true']", mosaic::tile(1, true)))
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .elements("[data-mosaic-tile].matching-tile--incorrect")
            .await?
            .is_empty(),
        "Same-kind selection must not be a mistake"
    );
    zipeek_e2e::e2e_ensure!(
        driver.elements("[data-mosaic-inspect]").await?.is_empty(),
        "No tile inspection icons"
    );
    driver
        .element("[data-mosaic-inspector] [data-vocabulary-review-meaning] li")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .elements("[data-mosaic-inspector-word]")
            .await?
            .is_empty(),
        "Unmatched meaning must not reveal the answer"
    );
    driver.click(&mosaic::tile(1, true)).await?;
    ctx.checkpoint("word-mosaics-initial").await?;
    driver.click(&mosaic::tile(0, false)).await?;
    driver
        .query_single(format!("{}[aria-pressed='true']", mosaic::tile(0, false)))
        .await?;
    ctx.checkpoint("word-mosaics-first-selection").await?;
    driver.click(&mosaic::tile(1, true)).await?;
    ctx.checkpoint("word-mosaics-incorrect-pair").await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .elements("[data-mosaic-feedback] .sr-only")
            .await?
            .is_empty(),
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
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .elements("[data-mosaic-tile].matching-tile--incorrect")
            .await?
            .len(),
        2,
        "Both incorrect tiles must use the shared mismatch feedback"
    );
    for pair in 0..8 {
        for meaning in [false, true] {
            driver.click(&mosaic::tile(pair, meaning)).await?;
        }
        if pair == 0 {
            ctx.checkpoint("word-mosaics-first-correct-pair").await?;
        }
        let matched = driver.elements(&mosaic::matched_tiles(pair)).await?;
        zipeek_e2e::e2e_ensure_eq!(matched.len(), 2, "Matched pair {pair} must be marked");
    }

    driver.click(&mosaic::tile(0, false)).await?;
    driver.element("[data-mosaic-inspector-word]").await?;
    zipeek_e2e::e2e_ensure!(
        driver.elements("[data-mosaic-inspect]").await?.is_empty(),
        "Matched tiles need no separate inspection icon"
    );
    driver
        .element("[data-mosaic-progress][data-matched-count='8']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .elements("[data-mosaic-tile].matching-tile--matched")
            .await?
            .len(),
        16,
        "Matched tiles must use the shared success glow class"
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .elements("[data-exercise='word-mosaics'] [data-practice-feedback]")
            .await?
            .is_empty(),
        "Mosaics must not render a redundant verdict panel"
    );
    zipeek_e2e::e2e_ensure!(
        driver.elements("[data-mosaic-tile] svg").await?.is_empty(),
        "Mosaic tiles must not render redundant state icons"
    );
    driver.click(mosaic::CONTINUE).await?;
    driver
        .element("[data-mosaic-progress][data-matched-count='0']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        session::current_position(driver).await?,
        before + 1,
        "Completion must advance the saved session exactly once"
    );
    ctx.checkpoint("word-mosaics-round-complete").await?;
    Ok(())
}
