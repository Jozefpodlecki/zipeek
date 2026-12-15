use zipeek_e2e::page_objects::{WebDriverActions, shell, sql_terminal, writing};
use zipeek_e2e::{ChromeDevTools, Harness, HarnessResult, ScenarioContext, SuiteKind};

async fn original_strokes_load_from_dictionary(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let chrome = ChromeDevTools::new(driver);
    chrome.network_enabled().await?;
    chrome.block_patterns(&["*hanzi-strokes/*"]).await?;
    ctx.open_route("/hanzi-studio?word_id=17").await?;
    zipeek_e2e::e2e_ensure_eq!(
        writing::assessment_phase(driver).await?,
        "ready",
        "Writing must have usable database geometry while stroke JSON URLs are blocked"
    );
    driver.query_single(writing::HANZI_NEXT_STROKE).await?;
    ctx.checkpoint("dictionary-stroke-geometry-ready").await?;
    let characters = driver.find_all_css("[data-write-hanzi-character]").await?;
    characters
        .get(1)
        .ok_or("Expected a second glyph in the selected word")?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        writing::assessment_phase(driver).await?,
        "ready",
        "Switching to a multi-stroke glyph must load its database reference"
    );
    ctx.checkpoint("dictionary-second-glyph-ready").await?;
    driver.refresh().await?;
    shell::ready(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        writing::assessment_phase(driver).await?,
        "ready",
        "Database stroke lookup must survive reload"
    );
    ctx.open_route("/write-hanzi?word_id=17").await?;
    driver.query_single("[data-component='hanzi-studio'][data-studio-mode='write']").await?;
    zipeek_e2e::e2e_ensure_eq!(writing::assessment_phase(driver).await?, "ready", "Legacy writing links must preserve word selection");
    ctx.open_route("/debug").await?;
    sql_terminal::open(driver).await?;
    let result = sql_terminal::select_one(driver, "SELECT count(*) AS total, count(DISTINCT character) AS unique_glyphs, (SELECT stroke_count FROM graphic_handwriting_references WHERE character = '人') AS human_strokes FROM graphic_handwriting_references").await?;
    zipeek_e2e::e2e_ensure_eq!(result.get("total").map(String::as_str), Some("9574"));
    zipeek_e2e::e2e_ensure_eq!(
        result.get("unique_glyphs").map(String::as_str),
        Some("9574")
    );
    zipeek_e2e::e2e_ensure_eq!(result.get("human_strokes").map(String::as_str), Some("2"));
    ctx.checkpoint("stroke-database-coverage").await?;
    Ok(())
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    let result = harness
        .run(
            "original-strokes-from-dictionary",
            original_strokes_load_from_dictionary,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}

#[tokio::test]
async fn stroke_dictionary_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn stroke_dictionary_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
