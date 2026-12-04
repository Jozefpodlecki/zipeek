#[path = "personal_storage/navigation_contention.rs"]
mod navigation_contention;

use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn open_backup(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=learning").await?;
    ctx.driver
        .query_single("[data-learning-settings-tab=data]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-learning-backup-section] summary")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-personal-opfs-snapshot]")
        .await?;
    Ok(())
}

async fn snapshot_roundtrip(ctx: ScenarioContext) -> HarnessResult<()> {
    open_backup(&ctx).await?;
    ctx.driver
        .query_single("[data-personal-opfs-snapshot]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_with_text(
            "[data-personal-feedback]",
            "Private browser snapshot saved. Keep a downloaded backup for device loss.",
        )
        .await?;
    ctx.driver
        .query_single("[data-personal-load-snapshot]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_with_text(
            "[data-personal-feedback]",
            "Private snapshot loaded into the restore preview. Type REPLACE to apply it.",
        )
        .await?;
    let valid = ctx.driver.execute(
        "return JSON.parse(document.querySelector('[data-personal-import-text]').value).format === 'zipeek-personal-backup';",
        vec![],
    ).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(valid);
    ctx.checkpoint("private-snapshot-roundtrip").await?;
    Ok(())
}

async fn oversized_snapshot_is_rejected_before_byte_read(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    open_backup(&ctx).await?;
    let seeded = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/oversized_snapshot.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(seeded);
    ctx.driver
        .query_single("[data-personal-load-snapshot]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_with_text(
            "[data-personal-feedback]",
            "Private file exceeds the 2097152-byte limit",
        )
        .await?;
    let reads = ctx
        .driver
        .execute("return window.snapshotByteReads;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(reads, 0);
    Ok(())
}

async fn failed_snapshot_write_aborts_stream(ctx: ScenarioContext) -> HarnessResult<()> {
    open_backup(&ctx).await?;
    ctx.driver
        .execute(
            include_str!("../fixtures/browser_probes/app_reset/fail_snapshot_write.js"),
            vec![],
        )
        .await?;
    ctx.driver
        .query_single("[data-personal-opfs-snapshot]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_with_text(
            "[data-personal-feedback]",
            "Writing private file: Snapshot write fixture failure",
        )
        .await?;
    let aborted = ctx
        .driver
        .execute("return window.snapshotAbortCount;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(aborted, 1);
    Ok(())
}

async fn progress_wipe_blocks_new_session_admission(ctx: ScenarioContext) -> HarnessResult<()> {
    open_backup(&ctx).await?;
    ctx.driver
        .execute(
            include_str!("../fixtures/browser_probes/app_reset/pause_progress_snapshot.js"),
            vec![],
        )
        .await?;
    ctx.driver
        .query_single("[data-personal-history-delete]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_with_text("[role=alertdialog] button", "Wipe progress")
        .await?
        .click()
        .await?;
    let paused = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/app_reset/await_progress_snapshot.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(paused);
    let original = ctx.driver.window().await?;
    let other = ctx.driver.new_tab().await?;
    ctx.driver.switch_to_window(other.clone()).await?;
    ctx.driver
        .goto(format!("{}/#/settings", ctx.base_url.trim_end_matches('/')))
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
        .execute("window.resumeProgressSnapshot();", vec![])
        .await?;
    zipeek_e2e::e2e_ensure!(
        waiting,
        "A new app document cannot enter during the protected progress wipe"
    );
    ctx.driver
        .query_with_text(
            "[data-learning-data-feedback]",
            "Learning progress cleared. Personal collections and settings were kept.",
        )
        .await?;
    ctx.driver.switch_to_window(other).await?;
    ctx.driver
        .query_single("[data-component='settings-page']")
        .await?;
    Ok(())
}

async fn run_suite(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run("private_snapshot_roundtrip", snapshot_roundtrip)
        .await?;
    harness
        .run(
            "private_snapshot_size_limit",
            oversized_snapshot_is_rejected_before_byte_read,
        )
        .await?;
    harness
        .run(
            "private_snapshot_write_abort",
            failed_snapshot_write_aborts_stream,
        )
        .await?;
    harness
        .run(
            "progress_wipe_session_race",
            progress_wipe_blocks_new_session_admission,
        )
        .await?;
    harness
        .run(
            "word_sets_rapid_drawer_contention",
            navigation_contention::rapid_drawer_navigation_queues_personal_storage_operations,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn private_storage_at_root() -> HarnessResult<()> {
    run_suite(SuiteKind::Root).await
}

#[tokio::test]
async fn private_storage_at_pages() -> HarnessResult<()> {
    run_suite(SuiteKind::Pages).await
}
