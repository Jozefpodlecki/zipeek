use std::time::Duration;
use thirtyfour::prelude::*;
use zipeek_e2e::js_scripts::settings as zipeek_e2e_js_scripts_settings;
use zipeek_e2e::page_objects::settings;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, selectors::settings as selectors},
};

async fn font_and_tile_size_persist(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings").await?;
    driver.element(selectors::FONT_OPTIONS).await?;
    settings::choose_font(driver, "lxgw-wenkai").await?;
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
    settings::choose_character_size(driver, "extra-large").await?;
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
    driver
        .query_with_text("[data-duckdb-diagnostics] h3", "Dictionary")
        .await?;
    driver.element("[data-persistence-simulator]").await?;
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

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CleanupProbeSession {
    operations: Vec<String>,
    terminated: bool,
    detached_listeners: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CleanupProbeResult {
    sessions: Vec<CleanupProbeSession>,
    lock_released: bool,
}

async fn capture_cleanup_probe(
    ctx: &ScenarioContext,
    stall_flush: bool,
    expected_sessions: usize,
) -> HarnessResult<CleanupProbeResult> {
    let driver = &ctx.driver;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/settings/duckdb_cleanup_install.js"),
            vec![serde_json::json!(stall_flush)],
        )
        .await?;
    driver.click("[data-debug-tab='DuckDB']").await?;
    let result = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/settings/duckdb_cleanup_collect.js"),
            vec![serde_json::json!(expected_sessions)],
        )
        .await?
        .convert::<CleanupProbeResult>()?;
    zipeek_e2e::e2e_ensure!(
        result.lock_released,
        "Probe lock remained held after cleanup"
    );
    zipeek_e2e::e2e_ensure_eq!(result.sessions.len(), expected_sessions);
    for session in &result.sessions {
        zipeek_e2e::e2e_ensure!(session.terminated);
        for listener in ["message", "error", "close"] {
            zipeek_e2e::e2e_ensure!(
                session
                    .detached_listeners
                    .iter()
                    .any(|removed| removed == listener),
                "DuckDB listener was not detached after termination: {listener}"
            );
        }
        zipeek_e2e::e2e_ensure!(
            !session.operations.iter().any(|operation| {
                matches!(operation.as_str(), "DROP_FILE" | "DROP_FILES" | "RESET")
            }),
            "Active backing files must not be dropped or reset: {:?}",
            session.operations
        );
    }
    Ok(result)
}

async fn duckdb_graceful_cleanup(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/debug").await?;
    let result = capture_cleanup_probe(&ctx, false, 2).await?;
    zipeek_e2e::e2e_ensure_eq!(
        result.sessions[0].operations.as_slice(),
        [
            "CHECKPOINT",
            "DISCONNECT",
            "FLUSH_FILES",
            "FLUSH_ACK",
            "TERMINATE"
        ]
    );
    zipeek_e2e::e2e_ensure_eq!(
        result.sessions[1].operations.as_slice(),
        ["DISCONNECT", "FLUSH_FILES", "FLUSH_ACK", "TERMINATE"]
    );
    ctx.driver
        .query(By::XPath(
            "//dt[normalize-space()='Storage compatibility']/following-sibling::dd[1][starts-with(normalize-space(.), 'v')]",
        ))
        .single()
        .await?;
    ctx.checkpoint("duckdb-graceful-flush-and-reopen").await?;
    Ok(())
}

async fn duckdb_stalled_flush_releases_worker_and_lock(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/debug").await?;
    let result = capture_cleanup_probe(&ctx, true, 1).await?;
    zipeek_e2e::e2e_ensure_eq!(
        result.sessions[0].operations.as_slice(),
        [
            "CHECKPOINT",
            "DISCONNECT",
            "FLUSH_FILES",
            "FLUSH_STALLED",
            "TERMINATE"
        ]
    );
    ctx.driver
        .query_with_text(
            "[data-duckdb-diagnostics] [role='alert']",
            "Storage compatibility check failed",
        )
        .await?;
    ctx.driver
        .click("[data-error-code='DUCKDB_COMPATIBILITY'] summary")
        .await?;
    ctx.driver
        .query_with_text(
            "[data-error-code='DUCKDB_COMPATIBILITY'] pre",
            "Flushing DuckDB files exceeded 10000 ms",
        )
        .await?;
    ctx.checkpoint("duckdb-stalled-flush-terminated").await?;
    Ok(())
}

async fn runtime_identity_and_drawer(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";
    driver
        .execute(
            zipeek_e2e_js_scripts_settings::DIAGNOSTICS_RUNTIME_IDENTITY,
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
    let workflow = driver
        .element("nav[aria-label='Simulation workflow']")
        .await?;
    zipeek_e2e::e2e_ensure!(!workflow.text().await?.contains("Recording"));
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-simulator-configuration-summary]")
            .await?
    );
    let run = "button[aria-label='Run learning simulator']";
    for label in [
        "Run learning simulator",
        "Preview simulation",
        "Open execution report",
    ] {
        let selector = format!("[data-simulator-toolbar] button[aria-label='{label}']");
        let button = driver.element(&selector).await?;
        zipeek_e2e::e2e_ensure!(button.text().await?.is_empty());
        zipeek_e2e::e2e_ensure!(button.attr("title").await?.is_some());
        driver.element(&format!("{selector} svg")).await?;
    }
    driver.click(run).await?;
    driver.element("[role='alertdialog']").await?;
    let summary = driver.element("[data-simulator-confirm-summary]").await?;
    let summary_text = summary.text().await?;
    for label in ["month", "vocabulary", "Hanzi", "radicals", "grammar"] {
        zipeek_e2e::e2e_ensure!(summary_text.contains(label));
    }
    let cancel = driver
        .element("[data-cancel-action='confirmation'][aria-label='Cancel']")
        .await?;
    let confirm = driver
        .element("[data-confirm-action='simulator-run'][aria-label='Start simulation']")
        .await?;
    zipeek_e2e::e2e_ensure!(cancel.text().await?.is_empty());
    zipeek_e2e::e2e_ensure!(confirm.text().await?.is_empty());
    driver
        .element("[data-confirm-action='simulator-run'] svg")
        .await?;
    driver.click("[data-cancel-action='confirmation']").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css("[role='alertdialog']"))
            .not_exists()
            .await?
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-status]").await?);

    driver.click_with_text("button", "Small scenario").await?;
    driver
        .click_with_text("nav[aria-label='Simulation workflow'] button", "Timing")
        .await?;
    let revisit = driver
        .element("[data-simulator-range='revisit-min'] input[type='number']")
        .await?;
    revisit.clear().await?;
    revisit.send_keys("14").await?;
    revisit.send_keys(Key::Tab).await?;
    driver
        .click_with_text("nav[aria-label='Simulation workflow'] button", "Targets")
        .await?;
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
            Duration::from_secs(90),
            Duration::from_millis(250),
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
        driver
            .is_present("[data-simulator-combined-progress]")
            .await?
    );
    let elapsed_metric = "[data-simulator-metric='elapsed']";
    let elapsed = driver.element(elapsed_metric).await?.text().await?;
    zipeek_e2e::e2e_ensure!(elapsed.contains("Elapsed"));
    zipeek_e2e::e2e_ensure!(!elapsed.contains("last update"));
    tokio::time::sleep(Duration::from_millis(1200)).await;
    zipeek_e2e::e2e_ensure_eq!(driver.element(elapsed_metric).await?.text().await?, elapsed);
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present(
                "[data-simulator-combined-progress] [aria-label='Current batch work units']"
            )
            .await?
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .element("[data-simulator-combined-progress] [aria-label='Simulation progress']")
            .await?
            .text()
            .await?
            .contains("0%")
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .is_present("nav[aria-label='Report sections'] button[disabled]")
            .await?
    );
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("dialog[data-context-drawer] header button[aria-label='Stop simulation']")
            .await?
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .is_present("dialog[data-context-drawer] header [aria-label='Failed']")
            .await?
    );
    driver
        .click_with_text("nav[aria-label='Report sections'] button", "Performance")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("nav[aria-label='Performance sections']")
            .await?
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-responsiveness]").await?);
    driver.click("[data-simulator-performance-toggle]").await?;
    driver.element("[data-simulator-responsiveness]").await?;
    driver
        .click("dialog[data-context-drawer] button[aria-label='Close']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query(By::Css("dialog[data-context-drawer]"))
            .not_exists()
            .await?
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-status]").await?);
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element("[data-simulator-toolbar] button[aria-label='Open execution report']")
            .await?
            .attr("title")
            .await?
            .as_deref(),
        Some("Execution report · Failed")
    );
    ctx.checkpoint("simulator-preflight-failure-before-replacement")
        .await?;
    driver
        .click("button[aria-label='Preview simulation']")
        .await?;
    let preview_error = driver
        .query_wait_single(
            "[data-simulator-error]",
            Duration::from_secs(90),
            Duration::from_millis(250),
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

async fn simulator_small_run_completes_without_audit(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/debug").await?;
    driver
        .click("[data-debug-tab='Learning Simulator']")
        .await?;
    driver.click_with_text("button", "Small scenario").await?;
    driver
        .click("button[aria-label='Run learning simulator']")
        .await?;
    driver
        .click("[data-confirm-action='simulator-run']")
        .await?;
    driver
        .query_wait_single(
            "[data-simulator-execution][data-simulator-stage='Complete']",
            Duration::from_secs(180),
            Duration::from_millis(250),
        )
        .await?;
    let progress = driver
        .element("[data-simulator-combined-progress] [aria-label='Simulation progress']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        progress.attr("aria-valuenow").await?.as_deref(),
        Some("100")
    );
    zipeek_e2e::e2e_ensure!(progress.text().await?.contains("100%"));
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[aria-label='Current batch work units']")
            .await?
    );
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-error]").await?);
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-simulator-verification-metrics]")
            .await?
    );
    driver
        .click_with_text("nav[aria-label='Report sections'] button", "Overview")
        .await?;
    let table = driver.element("[data-simulator-execution] table").await?;
    let text = table.text().await?;
    zipeek_e2e::e2e_ensure!(text.contains("Committed") && !text.contains("Verified"));
    driver
        .click_with_text("nav[aria-label='Report sections'] button", "Diagnostics")
        .await?;
    let trace = driver.element("[data-simulator-run-log]").await?;
    driver.click("[data-simulator-run-log] summary").await?;
    let trace_text = trace.text().await?;
    zipeek_e2e::e2e_ensure!(trace_text.contains("All recording batches committed"));
    zipeek_e2e::e2e_ensure!(!trace_text.contains("Verifying"));
    driver
        .click_with_text("nav[aria-label='Report sections'] button", "Exercises")
        .await?;
    driver.element("[data-simulator-outcomes]").await?;
    driver
        .click_with_text("[data-simulator-outcomes] button", "Accuracy")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_with_text("[data-simulator-outcomes] button", "Accuracy")
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("true")
    );
    driver
        .click("dialog[data-context-drawer] button[aria-label='Close']")
        .await?;
    zipeek_e2e::e2e_ensure!(!driver.is_present("[data-simulator-status]").await?);
    ctx.checkpoint("simulator-committed-without-post-recording-audit")
        .await?;
    Ok(())
}

async fn custom_dropdowns(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.viewport().responsive(320, 640, true).await?;
    ctx.open_route("/debug").await?;
    let driver = &ctx.driver;
    driver.click("[data-debug-tab='UI gallery']").await?;
    let selector = "[data-gallery-select='standard']";
    let trigger = driver.query_single(selector).await?;
    trigger.click().await?;
    driver
        .query_single("[data-gallery-select='standard'][aria-expanded='true']")
        .await?;
    trigger.send_keys(Key::Down).await?;
    trigger.send_keys(Key::Enter).await?;
    driver
        .query_single("[data-gallery-select='standard'][data-value='manual']")
        .await?;
    trigger.click().await?;
    trigger.send_keys(Key::Home).await?;
    trigger.send_keys(Key::Escape).await?;
    driver
        .query_single(
            "[data-gallery-select='standard'][data-value='manual'][aria-expanded='false']",
        )
        .await?;
    // Opening a second popup must clear the first popup's projected state.
    trigger.click().await?;
    driver
        .query_single("[data-gallery-select='standard'][aria-expanded='true']")
        .await?;
    let required = driver
        .query_single("[data-gallery-select='required']")
        .await?;
    required.click().await?;
    driver
        .query_single("[data-gallery-select='required'][aria-expanded='true']")
        .await?;
    driver
        .query_single(
            "[data-gallery-select='standard'][aria-expanded='false']:not([aria-activedescendant])",
        )
        .await?;
    required.send_keys(Key::Escape).await?;
    driver
        .query_single("[data-gallery-select='required'][aria-expanded='false']")
        .await?;
    let input = driver
        .query_single("[data-gallery-autocomplete='local']")
        .await?;
    input.send_keys("man").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='zh']")
        .await?;
    input.send_keys(Key::Down).await?;
    input.send_keys(Key::Enter).await?;
    zipeek_e2e::e2e_ensure_eq!(input.prop("value").await?.as_deref(), Some("Mandarin"));
    driver
        .query_single("[data-gallery-local-query='Mandarin']")
        .await?;
    driver
        .execute(
            zipeek_e2e_js_scripts_settings::CUSTOM_DROPDOWN_COMPOSITION,
            vec![serde_json::json!("start"), serde_json::json!("Jap")],
        )
        .await?;
    driver.query_single("[data-gallery-local-query='Mandarin'] [data-ui='autocomplete'][data-composing='true'] [data-gallery-autocomplete='local'][aria-expanded='false']").await?;
    driver
        .execute(
            zipeek_e2e_js_scripts_settings::CUSTOM_DROPDOWN_COMPOSITION,
            vec![serde_json::json!("end"), serde_json::json!("Jap")],
        )
        .await?;
    driver
        .query_single("[data-gallery-local-query='Jap']")
        .await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='ja']")
        .await?;
    input.send_keys(Key::Escape).await?;
    let remote = driver
        .query_single("[data-gallery-autocomplete='remote']")
        .await?;
    remote.send_keys("han").await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open[data-status='pending']")
        .await?;
    driver
        .execute(
            zipeek_e2e_js_scripts_settings::CUSTOM_DROPDOWN_PUBLISH,
            vec![serde_json::json!("stale")],
        )
        .await?;
    driver
        .query_single("[data-ui='dropdown-popup']:popover-open[data-status='pending']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .is_present("[data-ui='dropdown-popup']:popover-open [data-value='stale']")
            .await?
    );
    driver
        .execute(
            zipeek_e2e_js_scripts_settings::CUSTOM_DROPDOWN_PUBLISH,
            vec![serde_json::json!("current")],
        )
        .await?;
    driver
        .query_single(
            "[data-ui='dropdown-popup']:popover-open[data-status='ready'] [data-value='hanzi']",
        )
        .await?;
    remote.send_keys(Key::Down).await?;
    remote.send_keys(Key::Enter).await?;
    driver.query_single("[data-gallery-remote-query='Hanzi'] [data-gallery-autocomplete='remote'][aria-expanded='false']").await?;
    ctx.checkpoint("custom-dropdown-keyboard-and-mobile")
        .await?;
    Ok(())
}

async fn custom_input_controls(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.viewport().responsive(320, 640, true).await?;
    ctx.open_route("/debug").await?;
    let driver = &ctx.driver;
    driver.click("[data-debug-tab='UI gallery']").await?;
    let checkbox = driver
        .query_single("[data-gallery-checkbox='standard']:checked")
        .await?;
    checkbox.send_keys(" ").await?;
    driver
        .query_single("[data-gallery-checkbox='standard']:not(:checked)")
        .await?;
    driver
        .query_single("[data-gallery-switch='standard'][aria-checked='false']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-gallery-checkbox='standard']:checked")
        .await?;
    driver
        .query_single("[data-gallery-checkbox='mixed']:indeterminate")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-gallery-checkbox='mixed']:checked:not(:indeterminate)")
        .await?;
    driver
        .query_single("[data-gallery-checkbox='rejected']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-gallery-checkbox='rejected']:checked")
        .await?;
    driver
        .query_single("[data-gallery-checkbox='disabled']:disabled")
        .await?;
    driver
        .query_single("[data-gallery-switch='disabled']:disabled")
        .await?;
    driver
        .query_single("[data-gallery-radio='2']:checked")
        .await?
        .send_keys(Key::Right)
        .await?;
    driver
        .query_single("[data-gallery-radio='3']:checked")
        .await?
        .send_keys(Key::Right)
        .await?;
    driver
        .query_single("[data-gallery-radio='1']:checked")
        .await?;
    driver
        .query_single("[data-gallery-radio='4']:disabled")
        .await?;
    driver
        .query_single("[data-gallery-radio-disabled-group='1']:disabled:checked")
        .await?;
    let slider = driver.query_single("#gallery-range").await?;
    slider.send_keys(Key::Right).await?;
    driver
        .query_single("[data-gallery-numeric-value='50']")
        .await?;
    let exact = driver
        .query_single("input[aria-label='Example range exact value']")
        .await?;
    exact.clear().await?;
    exact.send_keys("27").await?;
    exact.send_keys(Key::Tab).await?;
    driver
        .query_single("[data-gallery-numeric-value='30']")
        .await?;
    let number = driver
        .query_single("[data-gallery-number='commit']")
        .await?;
    number.clear().await?;
    number.send_keys("37").await?;
    number.send_keys(Key::Escape).await?;
    zipeek_e2e::e2e_ensure_eq!(number.prop("value").await?.as_deref(), Some("30"));
    number.clear().await?;
    number.send_keys("70").await?;
    number.send_keys(Key::Tab).await?;
    driver
        .query_single("[data-gallery-numeric-value='70']")
        .await?;
    let live = driver.query_single("[data-gallery-number='live']").await?;
    live.clear().await?;
    live.send_keys("23").await?;
    driver.query_single("[data-gallery-live-value='']").await?;
    live.clear().await?;
    live.send_keys("25").await?;
    driver
        .query_single("[data-gallery-live-value='25']")
        .await?;
    driver
        .query_single("[data-gallery-number='disabled']:disabled")
        .await?;
    driver
        .query_single("[data-gallery-slider='disabled']:disabled")
        .await?;
    let layout = driver
        .execute(
            include_str!("../fixtures/browser_probes/settings/custom_input_controls_layout.js"),
            vec![],
        )
        .await?
        .convert::<serde_json::Value>()?;
    zipeek_e2e::e2e_ensure_eq!(
        layout["touchTargets"].as_bool(),
        Some(true),
        "Control target geometry: {layout}"
    );
    zipeek_e2e::e2e_ensure_eq!(
        layout["noOverflow"].as_bool(),
        Some(true),
        "Control overflow: {layout}"
    );
    ctx.checkpoint("custom-input-controls-keyboard-and-mobile")
        .await?;
    Ok(())
}

async fn context_menu_actions(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.viewport().responsive(320, 640, true).await?;
    ctx.open_route("/debug").await?;
    let driver = &ctx.driver;
    driver.click("[data-debug-tab='UI gallery']").await?;
    let anchor = "[data-gallery-context-menu]";
    let popup = "[data-ui='context-menu'][aria-label='Example actions']:popover-open";
    let input = include_str!("../fixtures/browser_probes/settings/context_menu_input.js");
    driver.query_single(anchor).await?;
    for kind in ["right-click", "keyboard"] {
        let prevented = driver
            .execute(input, vec![anchor.into(), kind.into()])
            .await?
            .convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(prevented, "Context-menu event was not intercepted: {kind}");
        driver.query_single(popup).await?;
        driver
            .query_single(format!("{popup} [role='menuitem']:disabled"))
            .await?;
        let contained = driver
            .execute(
                include_str!("../fixtures/browser_probes/settings/context_menu_layout.js"),
                vec![anchor.into()],
            )
            .await?
            .convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(contained, "Menu must fit viewport and receive focus");
        let focused = driver
            .query_single(format!("{popup} [role='menuitem']:focus"))
            .await?;
        focused.send_keys(Key::Down).await?;
        driver
            .query_single(format!("{popup} [role='menuitem']:not(:disabled):focus"))
            .await?;
        focused.send_keys(Key::Escape).await?;
        driver
            .query_single(format!("{anchor}[aria-expanded='false']:focus"))
            .await?;
    }
    driver
        .execute(input, vec![anchor.into(), "touch-down".into()])
        .await?;
    tokio::time::sleep(Duration::from_millis(600)).await;
    driver
        .execute(input, vec![anchor.into(), "touch-up".into()])
        .await?;
    driver.query_single(popup).await?;
    let suppressed = driver
        .execute(input, vec![anchor.into(), "touch-click".into()])
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(suppressed, "Long press must not also activate the trigger");
    driver
        .query_single(format!("{popup} [role='menuitem']:not(:disabled)"))
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[role='status']", "Context menu action selected")
        .await?;
    driver
        .query_single(format!("{anchor}[aria-expanded='false']"))
        .await?;

    // Silent playback fixture has no exportable bytes, but the same shared
    // pronunciation menu must open and its ordinary Play action must still work.
    ctx.open_route("/browse/24").await?;
    let anchor = "[data-component='browse-detail'] [data-listen]";
    let popup = "[data-ui='context-menu'][aria-label='Pronunciation actions']:popover-open";
    driver.query_single(anchor).await?;
    let before = zipeek_e2e::page_objects::audio_probes::speech_events(driver).await?;
    driver
        .execute(input, vec![anchor.into(), "right-click".into()])
        .await?;
    let disabled = driver
        .query_with_text(
            format!("{popup} [role='menuitem']:disabled"),
            "Download audio",
        )
        .await?;
    zipeek_e2e::e2e_ensure_eq!(disabled.text().await?, "Download audio");
    let opened = zipeek_e2e::page_objects::audio_probes::speech_events(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(opened, before, "Opening the menu must not play audio");
    driver
        .query_single(format!("{popup} [role='menuitem']:not(:disabled)"))
        .await?
        .click()
        .await?;
    let played = zipeek_e2e::page_objects::audio_probes::speech_events(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        zipeek_e2e::page_objects::audio_probes::mandarin_speaks(&played).len(),
        zipeek_e2e::page_objects::audio_probes::mandarin_speaks(&before).len() + 1
    );
    ctx.checkpoint("pronunciation-context-menu").await?;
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
        .run("duckdb_graceful_cleanup", duckdb_graceful_cleanup)
        .await?;
    harness
        .run(
            "duckdb_stalled_flush",
            duckdb_stalled_flush_releases_worker_and_lock,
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
    harness
        .run(
            "simulator_small_run_completes_without_audit",
            simulator_small_run_completes_without_audit,
        )
        .await?;
    harness.run("custom_dropdowns", custom_dropdowns).await?;
    harness
        .run("custom_input_controls", custom_input_controls)
        .await?;
    harness
        .run("context_menu_actions", context_menu_actions)
        .await?;
    harness.finish().await
}
