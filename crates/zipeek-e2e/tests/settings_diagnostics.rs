use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, selectors::settings as selectors},
};

async fn font_and_tile_size_persist(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings").await?;
    driver.element(selectors::FONT_OPTIONS).await?;
    zipeek_e2e::page_objects::settings::choose_font(driver, "lxgw-wenkai").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .execute(
                zipeek_e2e::js_scripts::settings::SETTINGS_DIAGNOSTICS_FONT_AND_TILE_SIZE_PERSIST_01,
                vec![]
            )
            .await?
            .convert::<String>()?,
        "lxgw-wenkai"
    );
    zipeek_e2e::page_objects::settings::choose_character_size(driver, "extra-large").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .execute(
                zipeek_e2e::js_scripts::settings::SETTINGS_DIAGNOSTICS_FONT_AND_TILE_SIZE_PERSIST_02,
                vec![]
            )
            .await?
            .convert::<String>()?,
        "extra-large"
    );
    driver.refresh().await?;
    driver.element(selectors::FONT).await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element(selectors::FONT)
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("true")
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element(selectors::EXTRA_LARGE)
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("true")
    );
    driver.click(selectors::LARGE).await?;
    driver.element(selectors::LARGE_SELECTED).await?;
    driver.refresh().await?;
    driver.element(selectors::LARGE_SELECTED).await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_css(selectors::EXTRA_LARGE)
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("false"),
        "Choosing Large must deselect Extra Large even after reload"
    );
    ctx.checkpoint("font-preference-and-size-persisted").await?;
    Ok(())
}

async fn debug_reports_real_database_metadata(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    driver.click("[data-debug-tab='DuckDB']").await?;
    let diagnostics = driver.element(selectors::DIAGNOSTICS).await?;
    zipeek_e2e::e2e_ensure!(
        diagnostics
            .text()
            .await?
            .contains("Loaded dictionary storage")
    );
    driver.element(selectors::STATISTICS).await?;
    driver
        .query(By::XPath(
            "//section[@data-duckdb-diagnostics]//dt[normalize-space()='Block size (bytes)']",
        ))
        .single()
        .await?;
    let text = diagnostics.text().await?;
    zipeek_e2e::e2e_ensure!(text.contains("Storage compatibility"));
    zipeek_e2e::e2e_ensure!(
        !text.contains("Not recorded in manifest"),
        "Installed manifest lacks DuckDB version metadata"
    );
    zipeek_e2e::e2e_ensure!(
        !text.contains("DuckDB storage metadata unavailable"),
        "Browser must report real DuckDB block statistics: {text}"
    );
    ctx.checkpoint("duckdb-storage-diagnostics").await?;
    Ok(())
}

async fn runtime_identity_and_drawer(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";
    driver
        .execute(
            zipeek_e2e::js_scripts::settings::DIAGNOSTICS_RUNTIME_IDENTITY,
            vec![serde_json::json!(ua), serde_json::json!("Win32")],
        )
        .await?;
    driver.click("[data-debug-tab='DuckDB']").await?;
    driver.click("[data-debug-tab='Overview']").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.element("[data-runtime-os]").await?.text().await?,
        "Windows"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element("[data-runtime-architecture]")
            .await?
            .text()
            .await?,
        "x86-64"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element("[data-runtime-browser]")
            .await?
            .text()
            .await?,
        "Chromium 158.0.0.0"
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-context-drawer]").await?);
    driver.click("[data-runtime-raw]").await?;
    let drawer = driver.element("dialog[data-context-drawer][open]").await?;
    zipeek_e2e::e2e_ensure!(drawer.text().await?.contains(ua));
    zipeek_e2e::e2e_ensure!(drawer.text().await?.contains("Win32"));
    let close = driver.element("dialog[data-context-drawer] button").await?;
    close.send_keys(Key::Escape).await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css("dialog[data-context-drawer]"))
            .not_exists()
            .await?
    );
    ctx.checkpoint("parsed-runtime-identity-and-dismissed-drawer")
        .await?;
    Ok(())
}

async fn simulator_preflight_preserves_history(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    driver
        .click("[data-debug-tab='Learning Simulator']")
        .await?;
    driver.element("[data-learning-simulator]").await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-simulator-configuration-summary]")
            .await?
    );
    let run = "button[aria-label='Run learning simulator']";
    driver.click(run).await?;
    driver.element("[role='alertdialog']").await?;
    driver.click("[data-cancel-action='confirmation']").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css("[role='alertdialog']"))
            .not_exists()
            .await?
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-status]").await?);

    driver.click_with_text("button", "One-month diagnostic preset").await?;
    driver.click_with_text("nav[aria-label='Simulation workflow'] button", "Timing").await?;
    let revisit = driver.element("[data-simulator-range='revisit-min'] input[type='number']").await?;
    revisit.clear().await?;
    revisit.send_keys("14").await?;
    revisit.send_keys(Key::Tab).await?;
    driver.click_with_text("nav[aria-label='Simulation workflow'] button", "Targets").await?;
    let count = driver
        .element("[data-simulator-range='vocabulary'] input[type='number']")
        .await?;
    count.clear().await?;
    count.send_keys("4000").await?;
    count.send_keys(Key::Tab).await?;
    driver.click(run).await?;
    driver
        .click("[data-confirm-action='simulator-run']")
        .await?;
    let error = driver
        .query_wait_single(
            "[data-simulator-error]",
            std::time::Duration::from_secs(90),
            std::time::Duration::from_millis(250),
        )
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(
        error.contains("eligible vocabulary items") && error.contains("4000"),
        "The catalogue must accept the reviewed symbol at entry 133 and report the actual capacity failure: {error}"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element("[data-simulator-execution]")
            .await?
            .attr("data-simulator-stage")
            .await?
            .as_deref(),
        Some("Catalogue preflight")
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .element("[data-simulator-storage-status]")
            .await?
            .text()
            .await?
            .contains("replacement has not started")
    );
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-simulator-execution] [role='progressbar']")
            .await?
    );
    let elapsed_metric = "[data-simulator-metric='elapsed']";
    let elapsed = driver.element(elapsed_metric).await?.text().await?;
    zipeek_e2e::e2e_ensure!(elapsed.contains("Elapsed"));
    zipeek_e2e::e2e_ensure!(!elapsed.contains("last update"));
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    zipeek_e2e::e2e_ensure_eq!(
        driver.element(elapsed_metric).await?.text().await?,
        elapsed
    );
    zipeek_e2e::e2e_ensure!(
        !driver.is_present("[aria-label='Current batch SQL statements']").await?
    );
    driver
        .click_with_text("dialog[data-context-drawer] button", "Close")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css("dialog[data-context-drawer]"))
            .not_exists()
            .await?
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .element("[data-simulator-status]")
            .await?
            .text()
            .await?
            .contains("Run failed")
    );
    ctx.checkpoint("simulator-preflight-failure-before-replacement")
        .await?;
    driver
        .click("button[aria-label='Preview simulation']")
        .await?;
    let preview_error = driver
        .query_wait_single(
            "[data-simulator-error]",
            std::time::Duration::from_secs(90),
            std::time::Duration::from_millis(250),
        )
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(preview_error.contains("eligible vocabulary items"));
    zipeek_e2e::e2e_ensure!(
        driver
            .element("[data-simulator-storage-status]")
            .await?
            .text()
            .await?
            .contains("replacement has not started")
    );
    ctx.checkpoint("simulator-preview-preflight-non-destructive")
        .await?;

    Ok(())
}

#[tokio::test]
async fn settings_and_diagnostics() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run("font_and_tile_size_persist", font_and_tile_size_persist)
        .await?;
    harness
        .run(
            "debug_database_metadata",
            debug_reports_real_database_metadata,
        )
        .await?;
    harness
        .run("runtime_identity_and_drawer", runtime_identity_and_drawer)
        .await?;
    harness
        .run(
            "simulator_preflight_preserves_history",
            simulator_preflight_preserves_history,
        )
        .await?;
    harness.finish().await
}
