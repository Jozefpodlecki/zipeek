use std::time::Duration;
use thirtyfour::By;
use thirtyfour::prelude::ElementQueryable;
use thirtyfour::prelude::Key;
use thirtyfour::stringmatch::StringMatch;
use zipeek_e2e::harness::dom::DomSession;
use zipeek_e2e::{
    HarnessResult, ScenarioCase, ScenarioContext, SuiteKind, e2e_ensure,
    page_objects::{
        WebDriverActions,
        settings::{self, Section},
    },
    run_cases,
};

const NATIVE_FIXTURE: &str =
    include_str!("../fixtures/browser_probes/desktop_maintenance/native_bridge.js");

async fn pending_native_host(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/desktop_maintenance/host_readiness.js"
    ))
    .await?;
    ctx.driver.refresh().await?;
    let bootstrap = ctx
        .driver
        .query_single("html[data-e2e-host-readiness='waiting'] [data-loading='bootstrap']")
        .await?;
    e2e_ensure!(bootstrap.is_displayed().await?);
    let commands: Vec<String> = ctx
        .driver
        .execute("return hostReadinessFixture.commands", vec![])
        .await?
        .convert()?;
    e2e_ensure!(commands == vec!["load".to_owned()]);
    ctx.checkpoint("native-host-waiting").await
}

async fn native_startup_waits_for_host(ctx: ScenarioContext) -> HarnessResult<()> {
    pending_native_host(&ctx).await?;
    ctx.driver
        .execute("hostReadinessFixture.resolve();", vec![])
        .await?;
    ctx.driver
        .query_single("[data-component='app-shell']")
        .await?;
    let commands: Vec<String> = ctx
        .driver
        .execute("return hostReadinessFixture.commands", vec![])
        .await?
        .convert()?;
    e2e_ensure!(
        commands.first().map(String::as_str) == Some("load")
            && commands
                .iter()
                .filter(|command| command.as_str() == "load")
                .count()
                == 1
            && commands.iter().any(|command| command == "database_open")
    );
    ctx.checkpoint("native-host-ready").await
}

async fn native_startup_rejects_failed_host(ctx: ScenarioContext) -> HarnessResult<()> {
    pending_native_host(&ctx).await?;
    ctx.driver
        .execute(
            "hostReadinessFixture.reject({kind:'host_initialization_failed',details:'Fixture setup failure'});",
            vec![],
        )
        .await?;
    let failure = ctx.driver.query_single("#error:not([hidden])").await?;
    e2e_ensure!(failure.is_displayed().await?);
    let commands: Vec<String> = ctx
        .driver
        .execute("return hostReadinessFixture.commands", vec![])
        .await?
        .convert()?;
    e2e_ensure!(commands == vec!["load".to_owned()]);
    ctx.checkpoint("native-host-failure").await
}

async fn no_native_controls(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=ai").await?;
    e2e_ensure!(ctx.driver.find_all(By::Css("[data-model-downloads],[data-settings-tab-button='updates'],[data-app-update-notice]")).await?.is_empty());
    ctx.checkpoint("hosted-maintenance-controls-absent").await?;
    Ok(())
}

async fn native_controls(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=updates").await?;
    let updates = ctx.driver.query_single("[data-app-updates]").await?;
    e2e_ensure!(
        updates.text().await?.contains("Installed version")
            && updates.text().await?.contains("0.1.0")
    );
    ctx.driver
        .query_single("[data-update-download]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-update-install]")
        .await?
        .click()
        .await?;
    ctx.driver.query_single("[data-app-updates]").await?;
    ctx.driver
        .query(By::Css("[data-app-updates] [role='alert']"))
        .with_text(StringMatch::new("Fixture cleanup failed").partial())
        .first()
        .await?;
    let calls: Vec<u64> = ctx.driver.execute("return [maintenanceFixture.checks,maintenanceFixture.downloads,maintenanceFixture.installs]",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure_eq!(calls, vec![1, 1, 1]);
    ctx.driver
        .query_single("[data-update-install]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-app-updates] [role='alert']"))
        .with_text(StringMatch::new("Fixture cleanup failed 2").partial())
        .first()
        .await?;
    let calls: Vec<u64> = ctx.driver.execute("return [maintenanceFixture.checks,maintenanceFixture.downloads,maintenanceFixture.installs]",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure_eq!(calls, vec![1, 1, 2]);
    ctx.checkpoint("native-update-retry-after-cleanup-failure")
        .await?;
    settings::select_section(&ctx.driver, Section::Ai).await?;
    ctx.driver
        .query_single("[data-ai-settings-subtab='models']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-model-download='fixture-model']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-model-cancel='fixture-model']")
        .await?
        .click()
        .await?;
    let resume = ctx
        .driver
        .query(By::Css(
            "[data-model-download='fixture-model'][aria-label='Resume download']",
        ))
        .first()
        .await?;
    resume.click().await?;
    ctx.driver
        .query_single("[data-model-cancel='fixture-model']")
        .await?;
    ctx.driver.execute("maintenanceFixture.model.status.phase='installed';maintenanceFixture.model.status.received=1024;",vec![]).await?;
    ctx.driver
        .query_single("[data-model-select='fixture-model']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css(
            "[data-model-pack='fixture-model'][data-model-selected='true']",
        ))
        .first()
        .await?;
    let starts: u64 = ctx
        .driver
        .execute("return maintenanceFixture.modelStarts", vec![])
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure_eq!(starts, 2);
    ctx.checkpoint("native-model-cancel-resume-select").await?;
    ctx.viewport().viewport(390, 844, true).await?;
    let model_fits: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_01.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    e2e_ensure!(model_fits);
    ctx.checkpoint("native-model-mobile-width").await?;
    ctx.driver
        .execute("window.location.hash='#/docs';", vec![])
        .await?;
    ctx.driver.query_single("[data-app-update-notice]").await?;
    let notice_fits: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_02.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    e2e_ensure!(notice_fits);
    ctx.checkpoint("native-update-mobile-notice").await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice] button"))
        .with_text("Later")
        .first()
        .await?
        .send_keys(Key::Enter)
        .await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice]"))
        .not_exists()
        .await?;
    ctx.checkpoint("native-update-later-preserves-page").await?;
    Ok(())
}

async fn native_service_start_failure(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    let driver = &ctx.driver;
    driver.click_css("[data-services-tab='managed']").await?;
    driver
        .query_single("[data-service-start='speech']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Speech: failed to start")
        .first()
        .await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text(StringMatch::new("Fixture startup failure").partial())
        .first()
        .await?;
    driver
        .query_single("[data-service-health='speech']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-native-service='speech'] [role='status']"))
        .with_text("Failed to start")
        .first()
        .await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text(StringMatch::new("Fixture startup failure").partial())
        .first()
        .await?;
    driver
        .query_single("[data-native-service='speech'] details summary")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-native-service='speech'] pre"))
        .with_text(StringMatch::new("fixture diagnostic").partial())
        .first()
        .await?;
    settings::select_section(driver, Section::Ai).await?;
    settings::select_section(driver, Section::Services).await?;
    driver.click_css("[data-services-tab='managed']").await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text(StringMatch::new("Fixture startup failure").partial())
        .first()
        .await?;
    let starts: u64 = driver
        .execute("return maintenanceFixture.serviceStarts", vec![])
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure_eq!(starts, 1);
    ctx.checkpoint("native-service-start-failure-persisted")
        .await
}

async fn native_service_startup_preference(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    let driver = &ctx.driver;
    driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    driver.click_css("[data-services-tab='managed']").await?;
    let disabled = "[data-service-startup='all'][aria-checked='false']:not(:disabled)";
    let enabled = "[data-service-startup='all'][aria-checked='true']:not(:disabled)";
    driver
        .query_single(disabled)
        .await?
        .send_keys(Key::Space)
        .await?;
    driver.query_single(enabled).await?;
    let starts: u64 = driver
        .execute("return maintenanceFixture.serviceStarts", vec![])
        .await?
        .convert()?;
    e2e_ensure!(
        starts == 0,
        "Changing startup preferences must not launch services immediately"
    );
    driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    driver.click_css("[data-services-tab='managed']").await?;
    driver.query_single(enabled).await?;
    driver
        .execute("maintenanceFixture.startupSaveFailure=true", vec![])
        .await?;
    driver
        .query_single(enabled)
        .await?
        .send_keys(Key::Space)
        .await?;
    let error = driver
        .query_single("[data-component='service-startup-settings'] [role='alert']")
        .await?
        .text()
        .await?;
    e2e_ensure!(
        error.contains("Fixture startup preference save failed"),
        "Startup save failures must be visible: {error}"
    );
    driver.query_single(enabled).await?;
    driver
        .execute("maintenanceFixture.startupSaveFailure=false", vec![])
        .await?;
    driver
        .query_single(enabled)
        .await?
        .send_keys(Key::Space)
        .await?;
    driver.query_single(disabled).await?;
    driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    driver.click_css("[data-services-tab='managed']").await?;
    driver.query_single(disabled).await?;
    ctx.checkpoint("native-service-startup-preference").await
}

async fn native_services_dashboard(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(&format!(
        "{}\n{}",
        NATIVE_FIXTURE,
        include_str!("../fixtures/browser_probes/settings/services_dashboard.js"),
    ))
    .await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    let driver = &ctx.driver;
    driver
        .query_single("[data-services-active='general']")
        .await?;
    driver.click_css("[data-services-tab='managed']").await?;
    driver
        .query(By::Css("[data-managed-service-summary]"))
        .with_text("1 of 3 services running")
        .first()
        .await?;
    driver
        .query(By::Css("[data-native-service='ai'] [role='status']"))
        .with_text("Running · Managed")
        .first()
        .await?;
    driver
        .query(By::Css("[data-native-service='image'] [role='status']"))
        .with_text("Ready · External")
        .first()
        .await?;
    driver
        .query_single("[data-service-stop='image'][disabled]")
        .await?;
    let trigger = "[data-native-service='ai'] [data-ui='info-button']";
    let popup = "[data-service-identity='ai']:popover-open";
    driver.click_css(trigger).await?;
    let details = driver.query_single(popup).await?;
    let text = details.text().await?;
    e2e_ensure!(text.contains("mistral.rs") && text.contains("43160"));
    e2e_ensure!(details.find_all(By::Css("pre")).await?.is_empty());
    details
        .find(By::Css("[aria-label='Copy diagnostics']"))
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Diagnostics copied")
        .first()
        .await?;
    let copied: String = driver
        .execute("return maintenanceFixture.copiedDiagnostics", vec![])
        .await?
        .convert()?;
    e2e_ensure!(copied.contains("Backend: mistral.rs") && copied.contains("Owned PID: 43160"));
    e2e_ensure!(copied.contains("Instance ID: 1215239e-294f-4413-ad95-c30ee88f7b7f"));
    e2e_ensure!(copied.contains("Configured model path: C:/models/fixture.gguf"));
    e2e_ensure!(
        details
            .find_all(By::Css("[data-part='process-identity'][open]"))
            .await?
            .is_empty()
    );
    details
        .find(By::Css("[data-part='process-identity'] summary"))
        .await?
        .click()
        .await?;
    e2e_ensure!(details.text().await?.contains("C:/models/fixture.gguf"));
    details
        .find(By::Css("[data-part='process-identity'] summary"))
        .await?
        .click()
        .await?;
    details
        .find(By::Css("[data-part='close']"))
        .await?
        .send_keys(Key::Escape)
        .await?;
    e2e_ensure!(driver.find_all_css(popup).await?.is_empty());
    for (width, height) in [
        (320, 568),
        (390, 800),
        (667, 375),
        (768, 800),
        (1280, 800),
        (1280, 400),
    ] {
        ctx.viewport().viewport(width, height, width < 768).await?;
        driver.click_css(trigger).await?;
        let details = driver.query_single(popup).await?;
        let layout: serde_json::Value = driver
            .execute(
                include_str!("../fixtures/browser_probes/settings/services_dashboard_layout.js"),
                vec![],
            )
            .await?
            .convert()?;
        e2e_ensure!(
            layout["fits"] == true && layout["noOverflow"] == true && layout["targets"] == true,
            "Services layout at {width}x{height}: {layout}"
        );
        e2e_ensure!(
            layout["popupNoOverflow"] == true
                && layout["popupTargets"] == true
                && layout["compact"] == true
                && layout["identityCollapsed"] == true,
            "Compact information at {width}x{height}: {layout}"
        );
        if width >= 768 && height >= 800 {
            e2e_ensure!(
                layout["compactHeight"] == true,
                "Compact desktop height: {layout}"
            );
        }
        details
            .find(By::Css("[data-part='process-identity'] summary"))
            .await?
            .click()
            .await?;
        let expanded: serde_json::Value = driver
            .execute(
                include_str!("../fixtures/browser_probes/settings/services_dashboard_layout.js"),
                vec![],
            )
            .await?
            .convert()?;
        e2e_ensure!(
            expanded["fits"] == true
                && expanded["popupNoOverflow"] == true
                && expanded["identityCollapsed"] == false
                && expanded["closeAndCopyReachable"] == true,
            "Expanded information at {width}x{height}: {expanded}"
        );
        details
            .find(By::Css("[data-part='process-identity'] summary"))
            .await?
            .click()
            .await?;
        details
            .find(By::Css("[data-part='close']"))
            .await?
            .click()
            .await?;
    }
    ctx.viewport().viewport(1280, 800, false).await?;
    driver
        .execute(
            "maintenanceFixture.serviceCheckErrors.ai = 'Fixture health check failed'",
            vec![],
        )
        .await?;
    driver.click_css("[data-service-health='ai']").await?;
    driver
        .query(By::Css("[data-native-service='ai'] [role='status']"))
        .with_text("Check failed")
        .first()
        .await?;
    driver.click_css(trigger).await?;
    let failed = driver.query_single(popup).await?;
    e2e_ensure!(
        failed
            .find(By::Css("[data-part='current-status']"))
            .await?
            .text()
            .await?
            .contains("Check failed")
    );
    e2e_ensure!(
        failed
            .text()
            .await?
            .contains("Last reported health: Healthy")
    );
    e2e_ensure!(failed.text().await?.contains("Last reported runtime"));
    failed
        .find(By::Css("[data-part='close']"))
        .await?
        .click()
        .await?;
    driver
        .execute("delete maintenanceFixture.serviceCheckErrors.ai", vec![])
        .await?;
    driver.click_css("[data-service-health='ai']").await?;
    driver
        .query(By::Css("[data-native-service='ai'] [role='status']"))
        .with_text("Running · Managed")
        .first()
        .await?;
    driver.click_css(trigger).await?;
    let recovered = driver.query_single(popup).await?;
    e2e_ensure!(
        recovered
            .find(By::Css("[data-part='current-status']"))
            .await?
            .text()
            .await?
            .contains("Running · Managed")
    );
    e2e_ensure!(
        !recovered
            .text()
            .await?
            .contains("Fixture health check failed")
    );
    recovered
        .find(By::Css("[data-part='close']"))
        .await?
        .click()
        .await?;
    ctx.checkpoint("native-services-dashboard").await
}

async fn open_export_query(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/debug").await?;
    ctx.driver
        .query_single("[data-debug-tab='SQL terminal']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[role=tab][aria-label=SQL]")
        .await?
        .click()
        .await?;
    let editor = ctx.driver.query_single("[data-debug-sql-input]").await?;
    editor.clear().await?;
    editor.send_keys("SELECT 'export-fixture' AS value").await?;
    ctx.driver
        .query_single("[data-debug-sql-run]")
        .await?
        .click()
        .await?;
    ctx.driver.query_single("[data-debug-sql-results]").await?;
    Ok(())
}

async fn browser_export_notifications(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_03.js"
    ))
    .await?;
    ctx.driver.refresh().await?;
    open_export_query(&ctx).await?;
    for format in ["csv", "json"] {
        ctx.driver
            .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
            .await?
            .click()
            .await?;
        ctx.driver
            .query_single(&format!(
                "[data-debug-sql-results] [data-debug-sql-export='{format}']"
            ))
            .await?
            .click()
            .await?;
        let notice = ctx
            .driver
            .query(By::Css("[data-component='app-toast']"))
            .with_text("Download requested")
            .first()
            .await?;
        let valid: bool = ctx.driver.execute_async(include_str!("../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_notice_04.js"),vec![format.into()]).await?.convert()?;
        e2e_ensure!(valid);
        e2e_ensure!(
            notice
                .find_all(By::Css("[aria-label='Show exported file in folder']"))
                .await?
                .is_empty()
        );
        notice
            .find(By::Css("[aria-label='Dismiss notification']"))
            .await?
            .click()
            .await?;
        ctx.driver
            .query(By::Css("[data-component='app-toast']"))
            .not_exists()
            .await?;
    }
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='json']")
        .await?
        .click()
        .await?;
    let notice = ctx
        .driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Download requested")
        .first()
        .await?;
    let dismiss = notice
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?;
    ctx.driver
        .execute("arguments[0].focus();", vec![dismiss.to_json()?])
        .await?;
    tokio::time::sleep(Duration::from_millis(4500)).await;
    e2e_ensure!(notice.is_displayed().await?);
    ctx.driver
        .execute("document.activeElement.blur();", vec![])
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .not_exists()
        .await?;
    ctx.checkpoint("browser-export-format-and-notification-lifetime")
        .await
}

async fn native_exports_and_health(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_05.js"
    ))
    .await?;
    ctx.driver.refresh().await?;
    open_export_query(&ctx).await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='csv']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Exporting CSV")
        .first()
        .await?;
    let notice = ctx
        .driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("CSV exported")
        .first()
        .await?;
    notice
        .find(By::Css("[aria-label='Show exported file in folder']"))
        .await?
        .click()
        .await?;
    let valid: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_06.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    e2e_ensure!(valid);
    notice
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .not_exists()
        .await?;
    ctx.driver
        .execute("exportFixture.fail=true;", vec![])
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='json']")
        .await?
        .click()
        .await?;
    let failure = ctx
        .driver
        .query(By::Css("[data-component='app-toast'][role=alert]"))
        .with_text("Fixture disk failure")
        .first()
        .await?;
    e2e_ensure!(
        failure
            .find_all(By::Css("[aria-label='Show exported file in folder']"))
            .await?
            .is_empty()
    );
    failure
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?
        .click()
        .await?;
    ctx.open_route("/settings?section=services").await?;
    ctx.driver
        .click_css("[data-services-tab='external']")
        .await?;
    for (state, label) in [
        ("reachable", "Reachable"),
        ("timeout", "Timed out"),
        ("authentication_required", "Authentication required"),
        ("no_models", "Reachable, no models available"),
    ] {
        ctx.driver
            .execute(
                "exportFixture.health={state:arguments[0],models:['fixture-model']};",
                vec![state.into()],
            )
            .await?;
        ctx.driver
            .query_single("[aria-label='Check external server health']")
            .await?
            .click()
            .await?;
        ctx.driver
            .query(By::Css("[data-external-service] [role=status]"))
            .with_text(label)
            .first()
            .await?;
    }
    let external = ctx.driver.query_single("[data-external-service]").await?;
    let input = external.find(By::Css("input")).await?;
    input.clear().await?;
    input.send_keys("https://example.com/v1").await?;
    e2e_ensure!(
        !external
            .find(By::Css("[aria-label='Check external server health']"))
            .await?
            .is_enabled()
            .await?
    );
    external.find(By::Css("[role=alert]")).await?;
    ctx.checkpoint("native-export-receipt-failure-and-health-states")
        .await
}

async fn native_database_resource_preferences(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=database").await?;
    let selector = "[data-database-settings] button[data-part='trigger'][aria-label='Dictionary Memory limit']";
    let save = "[aria-label='Save database settings']";
    let memory = ctx.driver.query_single(selector).await?;
    e2e_ensure!(!ctx.driver.query_single(save).await?.is_enabled().await?);
    memory.click().await?;
    ctx.driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='2048']")
        .await?
        .click()
        .await?;
    let mode_selector =
        "[data-database-settings] button[data-part='trigger'][aria-label='Dictionary search plan']";
    let mode = ctx.driver.query_single(mode_selector).await?;
    mode.click().await?;
    ctx.driver
        .query_single("[data-ui='dropdown-popup']:popover-open [data-value='explain_only']")
        .await?
        .click()
        .await?;
    ctx.driver.query_single(save).await?.click().await?;
    ctx.driver
        .query(By::Css("[data-database-settings] [role='status']"))
        .with_text(StringMatch::new("Saved settings differ from startup configuration").partial())
        .first()
        .await?;
    let values: Vec<u64> = ctx.driver.execute(
        "return [maintenanceFixture.resources.saved.dictionary.memory_mib, maintenanceFixture.resources.saved.personal.memory_mib, maintenanceFixture.resources.startup.dictionary.memory_mib, maintenanceFixture.resourceSaves]",
        vec![],
    ).await?.convert()?;
    e2e_ensure!(values == vec![2048, 4096, 4096, 1]);
    let modes: Vec<String> = ctx.driver.execute(
        "return [maintenanceFixture.resources.saved.search_plan_mode, maintenanceFixture.resources.startup.search_plan_mode]",
        vec![],
    ).await?.convert()?;
    e2e_ensure!(modes == vec!["explain_only".to_owned(), "normal".to_owned()]);
    settings::select_section(&ctx.driver, Section::Appearance).await?;
    settings::select_section(&ctx.driver, Section::Database).await?;
    let selected = ctx
        .driver
        .query_single(selector)
        .await?
        .attr("data-value")
        .await?;
    e2e_ensure!(selected.as_deref() == Some("2048"));
    let mode = ctx
        .driver
        .query_single(mode_selector)
        .await?
        .attr("data-value")
        .await?;
    e2e_ensure!(mode.as_deref() == Some("explain_only"));
    ctx.checkpoint("native-database-resource-preferences").await
}

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new(
            "native_startup_waits_for_host",
            native_startup_waits_for_host,
        ),
        ScenarioCase::new(
            "native_startup_rejects_failed_host",
            native_startup_rejects_failed_host,
        ),
        ScenarioCase::new("maintenance_browser_absent", no_native_controls),
        ScenarioCase::new("maintenance_native_controls", native_controls),
        ScenarioCase::new(
            "native_database_resource_preferences",
            native_database_resource_preferences,
        ),
        ScenarioCase::new("native_service_start_failure", native_service_start_failure),
        ScenarioCase::new("native_services_dashboard", native_services_dashboard),
        ScenarioCase::new(
            "native_service_startup_preference",
            native_service_startup_preference,
        ),
        ScenarioCase::new("browser_export_notifications", browser_export_notifications),
        ScenarioCase::new("native_exports_and_health", native_exports_and_health),
    ]
}

#[tokio::test]
async fn service_startup_preference_root() -> HarnessResult<()> {
    run_cases(
        SuiteKind::Root,
        vec![ScenarioCase::new(
            "native_service_startup_preference",
            native_service_startup_preference,
        )],
    )
    .await
}

#[tokio::test]
async fn desktop_maintenance_root() -> HarnessResult<()> {
    run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn desktop_maintenance_pages() -> HarnessResult<()> {
    run_cases(SuiteKind::Pages, scenarios()).await
}
