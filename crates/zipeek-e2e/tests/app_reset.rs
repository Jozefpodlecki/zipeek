use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, WebElementQueryActions},
};

async fn seed_personal_data(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=reset").await?;
    ctx.driver
        .query_single("[data-component='reset-settings']")
        .await?;
    let seeded = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/app_reset_seeded_01.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(seeded);
    Ok(())
}

async fn assert_reset_finished(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.driver
        .query_single("[data-component='welcome-landing']")
        .await?;
    let checked = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/app_reset_checked_02.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        checked,
        "Reset must clear app data, retain unrelated storage and return to fresh landing"
    );
    ctx.checkpoint("reset-completed-landing").await?;
    Ok(())
}

async fn confirmation_and_cleanup(ctx: ScenarioContext) -> HarnessResult<()> {
    seed_personal_data(&ctx).await?;
    ctx.driver
        .query_single("[data-reset-app]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-cancel-action=confirmation]")
        .await?
        .click()
        .await?;
    zipeek_e2e::page_objects::browser::wait_for_confirmation_closed(&ctx.driver).await?;
    let retained = ctx
        .driver
        .execute(
            include_str!("../fixtures/browser_probes/app_reset/app_reset_retained_03.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        retained,
        "Cancel must preserve personal data and must not authorize reset"
    );
    ctx.checkpoint("reset-cancelled").await?;
    ctx.driver
        .query_single("[data-reset-app]")
        .await?
        .send_keys(thirtyfour::prelude::Key::Enter)
        .await?;
    ctx.driver.query_single("[role=alertdialog]").await?;
    let focused: bool = ctx
        .driver
        .execute(
            include_str!("../fixtures/browser_probes/app_reset/app_reset_probe_04.js"),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(focused);
    ctx.driver
        .active_element()
        .await?
        .send_keys(thirtyfour::prelude::Key::Shift + thirtyfour::prelude::Key::Tab)
        .await?;
    let trapped: bool = ctx
        .driver
        .execute(
            "return document.activeElement?.matches('[data-confirm-action=reset-app]');",
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(trapped);
    ctx.driver
        .active_element()
        .await?
        .send_keys(thirtyfour::prelude::Key::Tab)
        .await?;
    ctx.driver
        .active_element()
        .await?
        .send_keys(thirtyfour::prelude::Key::Escape)
        .await?;
    zipeek_e2e::page_objects::browser::wait_for_confirmation_closed(&ctx.driver).await?;
    let restored: bool = ctx
        .driver
        .execute(
            include_str!("../fixtures/browser_probes/app_reset/app_reset_probe_05.js"),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(restored);
    ctx.driver
        .query_single("[data-reset-app]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-confirm-action=reset-app]")
        .await?
        .click()
        .await?;
    assert_reset_finished(&ctx).await
}

async fn direct_url_requires_confirmation(ctx: ScenarioContext) -> HarnessResult<()> {
    seed_personal_data(&ctx).await?;
    ctx.driver
        .goto(format!(
            "{}/#/reset-app",
            ctx.base_url.trim_end_matches('/')
        ))
        .await?;
    ctx.driver.refresh().await?;
    let runner = ctx
        .driver
        .query_single("[data-component='reset-runner']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        runner
            .text()
            .await?
            .contains("Reset has not been confirmed")
    );
    let retained = ctx
        .driver
        .execute(
            "return localStorage.getItem('zipeek.reset.fixture') === 'private';",
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(retained);
    ctx.checkpoint("unconfirmed-reset-preserves-data").await?;
    Ok(())
}

async fn another_tab_blocks_reset(ctx: ScenarioContext) -> HarnessResult<()> {
    seed_personal_data(&ctx).await?;
    let original = ctx.driver.window().await?;
    let other = ctx.driver.new_tab().await?;
    ctx.driver.switch_to_window(other.clone()).await?;
    ctx.open_route("/settings?section=reset").await?;
    ctx.driver
        .query_single("[data-component='reset-settings']")
        .await?;
    ctx.driver.switch_to_window(original.clone()).await?;
    ctx.driver
        .query_single("[data-reset-app]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-confirm-action=reset-app]")
        .await?
        .click()
        .await?;
    let error = ctx.driver.query_single("[data-reset-error]").await?;
    zipeek_e2e::e2e_ensure!(error.text().await?.contains("Close other Zipeek tabs"));
    let retained = ctx
        .driver
        .execute(
            "return localStorage.getItem('zipeek.reset.fixture') === 'private';",
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(retained);
    ctx.checkpoint("other-tab-blocks-reset").await?;
    ctx.driver.switch_to_window(other).await?;
    ctx.driver.close_window().await?;
    ctx.driver.switch_to_window(original).await?;
    ctx.driver
        .query_single("[data-reset-retry]")
        .await?
        .click()
        .await?;
    assert_reset_finished(&ctx).await
}

async fn native_failure_requires_successful_retry(ctx: ScenarioContext) -> HarnessResult<()> {
    seed_personal_data(&ctx).await?;
    ctx.driver
        .execute(
            "localStorage.setItem('reset-fixture.fail-native', '1');",
            vec![],
        )
        .await?;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/app_reset/app_reset_probe_06.js"
    ))
    .await?;
    ctx.driver
        .query_single("[data-reset-app]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-confirm-action=reset-app]")
        .await?
        .click()
        .await?;
    let error = ctx.driver.query_single("[data-reset-error]").await?;
    zipeek_e2e::e2e_ensure!(error.text().await?.contains("Reset could not finish"));
    zipeek_e2e::e2e_ensure!(!error.text().await?.contains("Native reset fixture failure"));
    error.find_css("summary").await?.click().await?;
    zipeek_e2e::e2e_ensure!(
        error
            .find_css("pre")
            .await?
            .text()
            .await?
            .contains("Native reset fixture failure")
    );
    error.find_css("summary").await?.click().await?;
    let retained = ctx
        .driver
        .execute(
            "return localStorage.getItem('zipeek.reset.fixture') === 'private';",
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(retained);
    ctx.checkpoint("native-reset-failure").await?;
    ctx.driver
        .execute(
            "localStorage.removeItem('reset-fixture.fail-native');",
            vec![],
        )
        .await?;
    ctx.driver
        .query_single("[data-reset-retry]")
        .await?
        .click()
        .await?;
    assert_reset_finished(&ctx).await?;
    let calls = ctx
        .driver
        .execute(
            "return sessionStorage.getItem('reset-fixture.native-calls');",
            vec![],
        )
        .await?
        .convert::<String>()?;
    zipeek_e2e::e2e_ensure!(calls == "2");
    Ok(())
}

async fn startup_waits_for_destructive_operation(ctx: ScenarioContext) -> HarnessResult<()> {
    seed_personal_data(&ctx).await?;
    let original = ctx.driver.window().await?;
    let held = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/hold_storage_gate.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(held);
    let other = ctx.driver.new_tab().await?;
    ctx.driver.switch_to_window(other.clone()).await?;
    ctx.driver
        .goto(format!(
            "{}/#/settings?section=reset",
            ctx.base_url.trim_end_matches('/')
        ))
        .await?;
    let waiting = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/startup_waits_for_gate.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    ctx.driver.switch_to_window(original).await?;
    ctx.driver
        .execute("window.releaseStorageGate();", vec![])
        .await?;
    zipeek_e2e::e2e_ensure!(
        waiting,
        "New app documents must wait for the destructive-operation gate"
    );
    ctx.driver.switch_to_window(other).await?;
    ctx.driver
        .query_single("[data-component='reset-settings']")
        .await?;
    ctx.checkpoint("startup-resumes-after-storage-gate").await?;
    Ok(())
}

async fn run_suite(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run("reset_confirmation_and_cleanup", confirmation_and_cleanup)
        .await?;
    harness
        .run("reset_direct_url", direct_url_requires_confirmation)
        .await?;
    harness
        .run("reset_other_tab", another_tab_blocks_reset)
        .await?;
    harness
        .run(
            "reset_startup_gate",
            startup_waits_for_destructive_operation,
        )
        .await?;
    harness
        .run(
            "reset_native_failure",
            native_failure_requires_successful_retry,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn reset_at_development_root() -> HarnessResult<()> {
    run_suite(SuiteKind::Root).await
}

#[tokio::test]
async fn reset_at_pages_base_path() -> HarnessResult<()> {
    run_suite(SuiteKind::Pages).await
}
