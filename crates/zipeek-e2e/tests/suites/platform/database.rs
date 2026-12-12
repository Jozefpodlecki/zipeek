use super::bootstrap::capture_database_boundary;
use zipeek_e2e::js_scripts::platform;
use zipeek_e2e::page_objects::shell;

use std::time::Duration;
use zipeek_e2e::ChromeDevTools;
use zipeek_e2e::page_objects::sql_terminal;
use zipeek_e2e::page_objects::{WebDriverActions, WebElementQueryActions};
use zipeek_e2e::{HarnessResult, ScenarioContext};

pub async fn dictionary_failure_retry_and_real_read_only_queries(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = ctx.driver.clone();
    driver.set_script_timeout(Duration::from_secs(60)).await?;
    ctx.checkpoint("database-initial-state").await?;
    ChromeDevTools::new(&driver).network_enabled().await?;
    let blocked = driver
        .execute(
            platform::DATABASE_DICTIONARY_FAILURE_RETRY_AND_REAL_READ_ONLY_QUERIES_01,
            vec![],
        )
        .await?;
    ChromeDevTools::new(&driver)
        .blocked_urls(blocked.json())
        .await?;
    driver.goto(ctx.url("/")).await?;
    driver
        .query_single("html[data-database-state='failed']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver.find_all_css("[data-home]").await?.is_empty(),
        "The application must not display the home page while the dictionary has failed"
    );
    let failure_message = driver
        .find_css("[data-database-error-message]")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !failure_message.trim().is_empty(),
        "Database failures must explain what failed"
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_css("[data-database-retry]")
            .await?
            .is_enabled()
            .await?,
        "Database failure must offer an enabled retry action"
    );
    zipeek_e2e::e2e_ensure!(
        !failure_message.contains("JsValue") && !failure_message.contains("cargo make"),
        "Learner-facing errors must not contain raw browser errors or developer build commands"
    );
    let retry = driver.find_css("[data-database-retry]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        retry.attr("aria-label").await?.as_deref(),
        Some("Try again")
    );
    zipeek_e2e::e2e_ensure!(retry.text().await?.trim().is_empty());
    zipeek_e2e::e2e_ensure!(
        driver
            .find_css("section[aria-labelledby='dictionary-error-title'] img[src='brand/logo.svg']")
            .await?
            .is_displayed()
            .await?
    );
    let details = driver
        .find_css("[data-component='technical-details']")
        .await?;
    zipeek_e2e::e2e_ensure!(details.attr("open").await?.is_none());
    zipeek_e2e::e2e_ensure!(
        !details.find_css("pre").await?.is_displayed().await?,
        "Technical details must be collapsed initially"
    );
    details.find_css("summary").await?.click().await?;
    zipeek_e2e::e2e_ensure!(details.find_css("pre").await?.is_displayed().await?);
    details.find_css("summary").await?.click().await?;
    ctx.checkpoint_visible(
        "database-download-failed",
        "[data-database-state=\"failed\"]",
    )
    .await?;
    capture_database_boundary(&ctx, "failed").await?;
    let clear = driver
        .execute(
            platform::DATABASE_DICTIONARY_FAILURE_RETRY_AND_REAL_READ_ONLY_QUERIES_02,
            vec![],
        )
        .await?;
    ChromeDevTools::new(&driver)
        .blocked_urls(clear.json())
        .await?;
    driver
        .find_css("[data-database-retry]")
        .await?
        .click()
        .await?;
    shell::ready(&driver).await?;
    zipeek_e2e::e2e_ensure!(
        zipeek_e2e::page_objects::browser::dictionary_row_count(&driver).await? > 0,
        "Rust-owned initialization must expose verified dictionary row metadata after retry"
    );
    ctx.checkpoint_visible("database-retry-completed", "[data-database-state='ready']")
        .await?;
    ctx.checkpoint("database-verified-result").await?;
    Ok(())
}

pub async fn adapter_reads_all_rows_and_rejects_writes(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    sql_terminal::open(driver).await?;
    sql_terminal::assert_pagination(driver).await?;
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../zipeek-web/static/hanzi.manifest.json"
    ))
    .map_err(|error| error.to_string())?;
    let expected = manifest["rows"]
        .as_u64()
        .ok_or("Dictionary manifest has no row count")?
        .to_string();
    let rows = sql_terminal::select_one(
        driver,
        "SELECT count(*) AS total, count(DISTINCT id) AS unique_ids FROM lexical_entries",
    )
    .await?;
    zipeek_e2e::e2e_ensure_eq!(rows.get("total"), Some(&expected));
    zipeek_e2e::e2e_ensure_eq!(rows.get("unique_ids"), Some(&expected));
    let selected =
        sql_terminal::select_one(driver, "SELECT id FROM lexical_entries WHERE id = 17").await?;
    zipeek_e2e::e2e_ensure_eq!(selected.get("id").map(String::as_str), Some("17"));
    let error = sql_terminal::rejected(driver, "DELETE FROM lexical_entries WHERE id = 17").await?;
    zipeek_e2e::e2e_ensure!(
        error.to_ascii_lowercase().contains("select"),
        "Write rejection must explain the read-only query contract: {error}"
    );
    let after =
        sql_terminal::select_one(driver, "SELECT count(*) AS total FROM lexical_entries").await?;
    zipeek_e2e::e2e_ensure_eq!(
        after.get("total"),
        Some(&expected),
        "Rejected writes must preserve every dictionary row"
    );
    ctx.checkpoint("database-read-only-confirmed").await?;
    Ok(())
}
