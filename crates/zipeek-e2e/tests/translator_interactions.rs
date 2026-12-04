use thirtyfour::prelude::Key;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, translator},
};

async fn input_validation_and_clearing(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/sentences").await?;
    driver.element(translator::ROOT).await?;
    let input = driver.element(translator::INPUT).await?;
    let submit = driver.element(translator::SUBMIT).await?;
    zipeek_e2e::e2e_ensure!(
        !submit.is_enabled().await?,
        "Empty translation should not be submitted"
    );
    input.send_keys("你好").await?;
    zipeek_e2e::e2e_ensure_eq!(input.prop("value").await?.as_deref(), Some("你好"));
    let clear = driver.element(translator::CLEAR).await?;
    clear.click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element(translator::INPUT)
            .await?
            .prop("value")
            .await?
            .as_deref(),
        Some("")
    );
    zipeek_e2e::e2e_ensure!(
        !driver
            .element(translator::SUBMIT)
            .await?
            .is_enabled()
            .await?
    );
    ctx.checkpoint("translation-input-validation").await?;
    Ok(())
}

async fn direction_switch_updates_input_contract(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/sentences").await?;
    driver.element(translator::ROOT).await?;
    zipeek_e2e::e2e_ensure_eq!(driver.elements(translator::DIRECTION).await?.len(), 1);
    for (index, expected) in ["English source sentence", "Chinese source sentence", "English source sentence"].into_iter().enumerate() {
        translator::choose_direction(driver, index % 2).await?;
        zipeek_e2e::e2e_ensure_eq!(
            driver.element(translator::INPUT).await?.attr("aria-label").await?.as_deref(),
            Some(expected)
        );
    }
    ctx.checkpoint("translation-direction-switch").await?;
    Ok(())
}

async fn generation_suggestions_dismiss_without_clearing_query(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/sentences?mode=generate").await?;
    let input = driver.query_single("#sentence-vocabulary").await?;
    input.send_keys("上街").await?;
    let popup = "[data-sentence-vocabulary-popup]";
    driver.query_first(format!("{popup}[data-open='true'] [role='option']")).await?;
    let options = driver.find_all_css(format!("{popup} [role='option']")).await?;
    zipeek_e2e::e2e_ensure!(!options.is_empty() && options.len() <= 5);
    input.send_keys(Key::Escape).await?;
    driver.query_single(format!("{popup}[data-open='false']")).await?;
    zipeek_e2e::e2e_ensure_eq!(input.prop("value").await?.as_deref(), Some("上街"));
    input.send_keys(Key::Down).await?;
    driver.query_single(format!("{popup}[data-open='true']")).await?;
    driver.query_single("[data-component='translate-sentence-page'] h1").await?.click().await?;
    driver.query_single(format!("{popup}[data-open='false']")).await?;
    input.send_keys(Key::Down).await?;
    driver.query_first(format!("{popup}[data-open='true'] [role='option']")).await?.click().await?;
    driver.query_single("button[aria-label='Remove target vocabulary']").await?;
    driver.query_single(format!("{popup}[data-open='false']")).await?;
    ctx.checkpoint("generation-vocabulary-dismissal").await?;
    Ok(())
}

async fn sentence_limit_discloses_remaining_near_capacity(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/sentences").await?;
    let input = driver.element(translator::INPUT).await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("#sentence-limit-status").await?.is_empty());
    input.send_keys("a".repeat(3600)).await?;
    driver.query_with_text("#sentence-limit-status", "400 characters remaining").await?;
    driver.element(translator::CLEAR).await?.click().await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("#sentence-limit-status").await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn translator_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run("translator-input-validation", input_validation_and_clearing)
        .await?;
    harness
        .run(
            "translator-direction-change",
            direction_switch_updates_input_contract,
        )
        .await?;
    harness.run("generation-vocabulary-dismissal", generation_suggestions_dismiss_without_clearing_query).await?;
    harness.run("sentence-limit-disclosure", sentence_limit_discloses_remaining_near_capacity).await?;
    harness.finish().await
}
