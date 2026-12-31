use serde::Deserialize;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, practice_config, practice_setup::*},
};

const BOARD: &str = "[data-matching-board]";

#[derive(Debug, Deserialize)]
struct LayoutReport {
    settled: bool,
    failures: Vec<String>,
}

async fn assert_layout(ctx: &ScenarioContext, name: &str) -> HarnessResult<()> {
    let report = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/matching_polygon_layout.js"),
            vec![],
        )
        .await?
        .convert::<LayoutReport>()?;
    zipeek_e2e::e2e_ensure!(
        report.settled && report.failures.is_empty(),
        "Matching layout failed at {name}: {report:?}"
    );
    ctx.checkpoint(name).await?;
    Ok(())
}

async fn content_layout(ctx: ScenarioContext, pinyin: bool) -> HarnessResult<()> {
    let setup = PracticeSetup::new(&ctx);
    setup.choose_only(ExerciseId::Matching).await?;
    setup.configure().await?;
    practice_config::set_checkbox(&ctx.driver, "[data-matching-pinyin] input", pinyin).await?;
    setup.start(BOARD).await?;
    let readings = ctx
        .driver
        .find_all_css(".polygon-tile-content span.text-muted")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !readings.is_empty() == pinyin,
        "Pinyin visibility must match the configured value"
    );
    for width in [1400, 768, 390] {
        ctx.viewport().responsive(width, 900, width < 640).await?;
        assert_layout(&ctx, &format!("normal-{width}")).await?;
    }
    ctx.driver.execute(
        "for (const text of document.querySelectorAll('.polygon-tile-content span[lang=zh]')) { text.style.fontSize = '78px'; text.style.lineHeight = '1.35'; }",
        vec![],
    ).await?;
    assert_layout(&ctx, "large-hanzi").await?;
    ctx.driver.execute(
        "document.querySelector('.polygon-tile-content span[lang=en]').textContent = 'a long dictionary meaning that requires several wrapped lines at a narrow viewport';",
        vec![],
    ).await?;
    assert_layout(&ctx, "long-meaning").await?;
    Ok(())
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    let with_pinyin = harness
        .run("matching-with-pinyin", |ctx| content_layout(ctx, true))
        .await;
    let without_pinyin = harness
        .run("matching-without-pinyin", |ctx| content_layout(ctx, false))
        .await;
    let cleanup = harness.finish().await;
    with_pinyin.and(without_pinyin).and(cleanup)
}

#[tokio::test]
async fn matching_geometry_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn matching_geometry_pages() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
