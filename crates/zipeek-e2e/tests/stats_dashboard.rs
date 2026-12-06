use std::time::Duration;
use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn stats_route_and_sections(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/stats").await?;
    driver.element("[data-stats-page]").await?;
    for tab in ["overview", "vocabulary", "skills", "review", "history"] {
        driver.click(&format!("[data-stats-tab='{tab}']")).await?;
        let panel = driver
            .query_wait_single(
                format!("[data-stats-recorded-panel='{tab}'][aria-busy='false']"),
                Duration::from_secs(90),
                Duration::from_millis(250),
            )
            .await?;
        zipeek_e2e::e2e_ensure!(!panel.text().await?.contains("Statistics could not load"));
    }
    driver
        .element("[data-stats-history-view='timeline']")
        .await?;
    driver
        .click("[data-stats-history] button[aria-label='Table']")
        .await?;
    driver.element("[data-stats-history-view='table']").await?;
    driver
        .click("[data-stats-history] button[aria-label='Timeline']")
        .await?;
    driver
        .element("[data-stats-history-view='timeline']")
        .await?;

    let day = driver.query_first("[data-stats-history-day]").await?;
    let date = day
        .attr("data-stats-history-day")
        .await?
        .unwrap_or_default();
    zipeek_e2e::e2e_ensure!(!date.is_empty());
    day.click().await?;
    driver
        .element(&format!(
            "[data-stats-history-day='{date}'][aria-pressed='true']"
        ))
        .await?;
    driver.click("button[aria-label='Previous week']").await?;
    driver.element("[data-stats-recorded-panel='history'][aria-busy='false'] [data-stats-history-calendar]").await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-stats-history-day][aria-pressed='true']")
            .await?
    );
    driver.click("button[aria-label='Next week']").await?;
    driver
        .element(&format!("[data-stats-history-day='{date}']"))
        .await?;

    driver
        .click_with_text("[aria-label='History filters'] button", "Games")
        .await?;
    let search = driver.element("input[aria-label='Search history']").await?;
    search
        .send_keys("zzzz-no-matching-evidence-98b729c4")
        .await?;
    search.send_keys(Key::Tab).await?;
    let empty = driver.query_wait_single(
        "[data-stats-recorded-panel='history'][aria-busy='false'] [data-stats-history-view='timeline'][role='status']",
        Duration::from_secs(90),
        Duration::from_millis(250),
    ).await?;
    zipeek_e2e::e2e_ensure!(empty.text().await?.contains("No recorded activities"));
    driver
        .click("[data-stats-history] button[aria-label='Table']")
        .await?;
    driver
        .element("[data-stats-history-view='table'][role='status']")
        .await?;
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-stats-session-id]").await?);
    ctx.checkpoint("production-history-controls-and-empty-search")
        .await?;
    Ok(())
}

#[tokio::test]
async fn stats_dashboard_does_not_fabricate_learning_progress() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("stats_dashboard", stats_route_and_sections)
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
