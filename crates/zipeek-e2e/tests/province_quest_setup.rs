use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, games},
};

async fn setup_modes_are_independent(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/province-quest").await?;
    driver.query_single(games::PROVINCE_SETUP).await?;
    let buttons = driver
        .find_all_css("[data-province-difficulty] button, [data-province-support] button")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        buttons.len(),
        6,
        "Three difficulty modes and three learning-support modes must be selectable"
    );
    buttons[2].click().await?;
    buttons[4].click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        buttons[2].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        buttons[4].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        buttons[0].attr("aria-pressed").await?.as_deref(),
        Some("false")
    );
    let rounds = driver.find_all_css("[data-province-rounds] button").await?;
    let mistakes = driver
        .find_all_css("[data-province-mistakes] button")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(rounds.len(), 4);
    zipeek_e2e::e2e_ensure_eq!(mistakes.len(), 4);
    zipeek_e2e::e2e_ensure_eq!(
        rounds[1].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        mistakes[3].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    rounds[3].click().await?;
    mistakes[0].click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        rounds[3].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        mistakes[0].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        buttons[2].attr("aria-pressed").await?.as_deref(),
        Some("true")
    );
    Ok(())
}

#[tokio::test]
async fn province_difficulty_and_reading_support_are_separate() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run(
            "province_difficulty_and_reading_support_are_separate",
            setup_modes_are_independent,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
