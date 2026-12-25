use thirtyfour::prelude::{By, WebElement};
use zipeek_e2e::learner::TranslationPage;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::*;

const ASSESS: &str = "[data-sentence-bank-assess]:not([disabled])";
const SAVE: &str = "[data-sentence-bank-save]:not([disabled])";
const ENTRY: &str = "[data-sentence-bank-entry]";

async fn saved_entry(ctx: &ScenarioContext, hanzi: &str) -> HarnessResult<WebElement> {
    let label = ctx
        .driver
        .query_with_text(format!("{ENTRY} p[lang='cmn']"), hanzi)
        .await?;
    Ok(label.find(By::XPath("..")).await?)
}

async fn create_set(ctx: &ScenarioContext, name: &str) -> HarnessResult<()> {
    ctx.driver
        .query_single("#sentence-set-name:not([disabled])")
        .await?
        .send_keys(name)
        .await?;
    ctx.driver
        .query_single("[data-sentence-bank-create]:not([disabled])")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single(format!(
            "[data-sentence-bank-set-name='{name}'][aria-current='true']"
        ))
        .await?;
    Ok(())
}

async fn enter(ctx: &ScenarioContext, hanzi: &str) -> HarnessResult<()> {
    let input = ctx
        .driver
        .query_single("#sentence-bank-text:not([disabled])")
        .await?;
    input.clear().await?;
    input.send_keys(hanzi).await?;
    Ok(())
}

async fn assessed_sentences_persist_and_share_membership(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    ctx.configure_ai_fixture("success").await?;
    TranslationPage::new(&ctx)
        .configure("fixture-model")
        .await?;
    ctx.open_route("/profile").await?;
    ctx.driver
        .query_single("#profile-tab-sentence-sets")
        .await?
        .click()
        .await?;
    create_set(&ctx, "Bank travel fixture").await?;
    enter(&ctx, "我学校去。").await?;
    ctx.driver.query_single(ASSESS).await?.click().await?;
    ctx.driver
        .query_single("[data-sentence-bank-revision]")
        .await?;
    e2e_ensure!(ctx.driver.find_all_css(SAVE).await?.is_empty());
    ctx.driver
        .query_single("[data-sentence-bank-revision]")
        .await?
        .click()
        .await?;
    e2e_ensure!(ctx.driver.find_all_css(SAVE).await?.is_empty());
    ctx.driver.query_single(ASSESS).await?.click().await?;
    ctx.driver.query_single(SAVE).await?;
    ctx.driver
        .query_single("#sentence-bank-context")
        .await?
        .send_keys("I go to school.")
        .await?;
    e2e_ensure!(ctx.driver.find_all_css(SAVE).await?.is_empty());
    ctx.driver.query_single(ASSESS).await?.click().await?;
    ctx.driver.query_single(SAVE).await?.click().await?;
    let original = saved_entry(&ctx, "我去学校。").await?;
    let id = original
        .attr("data-sentence-bank-entry")
        .await?
        .ok_or("Missing saved sentence ID")?;
    create_set(&ctx, "Bank daily fixture").await?;
    enter(&ctx, "我去学校。").await?;
    ctx.driver.query_single(ASSESS).await?.click().await?;
    ctx.driver
        .query_single("[data-sentence-bank-existing]")
        .await?;
    ctx.driver.query_single(SAVE).await?.click().await?;
    let shared = saved_entry(&ctx, "我去学校。").await?;
    e2e_ensure_eq!(
        shared.attr("data-sentence-bank-entry").await?.as_deref(),
        Some(id.as_str())
    );
    ctx.driver.refresh().await?;
    ctx.driver
        .query_single("#profile-tab-sentence-sets")
        .await?
        .click()
        .await?;
    for name in ["Bank travel fixture", "Bank daily fixture"] {
        ctx.driver
            .query_single(format!(
                "[data-sentence-bank-set-name='{name}']:not([disabled])"
            ))
            .await?
            .click()
            .await?;
        ctx.driver
            .query_single(format!(
                "[data-sentence-bank-set-name='{name}'][aria-current='true']"
            ))
            .await?;
        let saved = saved_entry(&ctx, "我去学校。").await?;
        e2e_ensure_eq!(
            saved.attr("data-sentence-bank-entry").await?.as_deref(),
            Some(id.as_str())
        );
    }
    ctx.checkpoint("sentence-bank-assessment-shared-membership")
        .await
}

#[tokio::test]
async fn sentence_bank_profile_workflow() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run(
            "sentence-bank-profile-workflow",
            assessed_sentences_persist_and_share_membership,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}

#[tokio::test]
async fn sentence_bank_profile_workflow_pages() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Pages).await?;
    let result = harness
        .run(
            "sentence-bank-profile-workflow-pages",
            assessed_sentences_persist_and_share_membership,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
