use std::time::Duration;

use zipeek_e2e::{
    BrowserKind, Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

const ONBOARDING: &str = "[data-onboarding-form]";

async fn assert_reset_onboarding(ctx: &ScenarioContext, previous: &str) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .query_wait_single(
            ONBOARDING,
            Duration::from_secs(30),
            Duration::from_millis(250),
        )
        .await?;
    let current = driver
        .execute(
            "return localStorage.getItem('zipeek.installation.v1');",
            vec![],
        )
        .await?
        .convert::<String>()?;
    zipeek_e2e::e2e_ensure!(!current.is_empty() && current != previous);
    let hash = driver
        .execute("return location.hash;", vec![])
        .await?
        .convert::<String>()?;
    zipeek_e2e::e2e_ensure!(hash == "#/");
    Ok(())
}

async fn clear_local_storage(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/stats").await?;
    driver.element("[data-stats-page]").await?;
    let previous = driver.execute(
        "const identity = localStorage.getItem('zipeek.installation.v1'); localStorage.clear(); return identity;",
        vec![],
    ).await?.convert::<String>()?;
    assert_reset_onboarding(&ctx, &previous).await
}

async fn clear_origin(ctx: ScenarioContext) -> HarnessResult<()> {
    if ctx.browser != BrowserKind::Chrome {
        return Ok(());
    }
    let driver = &ctx.driver;
    ctx.open_route("/stats").await?;
    driver.element("[data-stats-page]").await?;
    let origin = driver
        .execute("return location.origin;", vec![])
        .await?
        .convert::<String>()?;
    let previous = driver
        .execute(
            "return localStorage.getItem('zipeek.installation.v1');",
            vec![],
        )
        .await?
        .convert::<String>()?;
    driver
        .cdp()
        .send_raw(
            "Storage.clearDataForOrigin",
            serde_json::json!({
                "origin": &origin,
                "storageTypes": "cache_storage",
            }),
        )
        .await?;
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    zipeek_e2e::e2e_ensure!(!driver.is_present(ONBOARDING).await?);
    driver
        .cdp()
        .send_raw(
            "Storage.clearDataForOrigin",
            serde_json::json!({
                "origin": origin,
                "storageTypes": "all",
            }),
        )
        .await?;
    assert_reset_onboarding(&ctx, &previous).await?;
    Ok(())
}

#[tokio::test]
async fn browser_storage_reset_returns_to_onboarding() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("storage_clear_local", clear_local_storage)
        .await;
    let result = match result {
        Ok(()) => harness.run("storage_clear_origin", clear_origin).await,
        Err(error) => Err(error),
    };
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
