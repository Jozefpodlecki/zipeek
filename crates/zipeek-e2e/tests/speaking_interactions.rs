use std::time::Duration;
use zipeek_e2e::js_scripts::practice;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::{WebDriverActions, audio_probes, practice_setup::*, selectors::speaking as recording, speaking}};

async fn speaking_compact_prompt_and_endless_launch(ctx: ScenarioContext) -> HarnessResult<()> {
    let setup = PracticeSetup::new(&ctx);
    let driver = &ctx.driver;
    setup.choose_only(ExerciseId::Speaking).await?;
    setup.configure().await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-exercise-preset]").await?.is_empty());
    setup.review(&VocabularyPreset::Dictionary).await?;
    driver.click("[data-setup-choice='∞']").await?;
    setup.launch_reviewed(speaking::TARGET).await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-component='speaking-target-selector']").await?.is_empty());
    let target = driver.query_single(speaking::TARGET).await?;
    zipeek_e2e::e2e_ensure!(!target.text().await?.trim().is_empty());
    let microphone = driver.query_single(recording::START).await?;
    zipeek_e2e::e2e_ensure_eq!(microphone.attr("aria-label").await?.as_deref(), Some("Record"));
    driver.query_single("[data-component='audio-waveform']").await?;
    driver.query_single(&format!("{}[disabled]", speaking::CONTINUE)).await?;
    ctx.checkpoint("speaking-endless-prompt").await?;
    Ok(())
}

async fn denied_microphone_can_retry(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    PracticeSetup::new(&ctx)
        .launch(ExerciseId::Speaking, speaking::TARGET)
        .await?;
    driver
        .query_wait_first(
            recording::INITIALIZED,
            Duration::from_secs(10),
            Duration::from_millis(100),
        )
        .await?;
    let installed = driver
        .execute(practice::SPEAKING_DENY_MICROPHONE, vec![])
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(installed, "Microphone permission fixture is unavailable");
    for attempt in 0..2 {
        driver.click(recording::START).await?;
        audio_probes::wait_for_recorder_phase(driver, "error").await?;
        zipeek_e2e::e2e_ensure!(
            driver.find_all_css(recording::PLAYBACK).await?.is_empty(),
            "Denied microphone attempt {attempt} must not create a playback element"
        );
    }
    zipeek_e2e::e2e_ensure_eq!(
        audio_probes::microphone_requests(driver).await?,
        2,
        "Both microphone attempts must reach the recording service"
    );
    driver.query_single(recording::ALERT).await?;
    driver.query_single(recording::START).await?;
    ctx.checkpoint("speaking-microphone-denied-retry").await?;
    Ok(())
}

async fn recording_capture_stop_playback_discard(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    PracticeSetup::new(&ctx)
        .launch(ExerciseId::Speaking, speaking::TARGET)
        .await?;
    driver
        .query_wait_first(
            recording::INITIALIZED,
            Duration::from_secs(10),
            Duration::from_millis(100),
        )
        .await?;
    zipeek_e2e::e2e_ensure!(
        audio_probes::install_capture_probe(driver).await?,
        "Chromium microphone fixture could not instrument the capture boundary"
    );
    driver.click(recording::START).await?;
    audio_probes::wait_for_recorder_phase(driver, "recording").await?;
    audio_probes::wait_for_capture_data(driver, 0).await?;
    driver.click(recording::STOP).await?;
    audio_probes::wait_for_recorder_phase(driver, "ready").await?;
    let playback = driver.query_single(recording::PLAYBACK).await?;
    let url = playback.attr("src").await?.unwrap_or_default();
    zipeek_e2e::e2e_ensure!(
        url.starts_with("blob:"),
        "Successful recording must produce browser-owned playback media, got {url:?}"
    );
    let counts = audio_probes::capture_counts(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        counts.requests,
        1,
        "Recording must request the microphone once"
    );
    zipeek_e2e::e2e_ensure!(counts.acquired > 0, "Recording must acquire a media track");
    zipeek_e2e::e2e_ensure!(
        counts.all_tracks_released(),
        "Stopping a recording must release every acquired track: acquired={}, stopped={}",
        counts.acquired,
        counts.stopped
    );
    ctx.checkpoint("speaking-recording-ready").await?;
    driver.click(&format!("{}:not([disabled])", recording::DISCARD)).await?;
    let discarded = audio_probes::capture_counts(driver).await?;
    zipeek_e2e::e2e_ensure!(
        discarded.revoked_url(&url),
        "Discard must revoke the original recording blob URL"
    );
    zipeek_e2e::e2e_ensure!(
        driver.find_all_css(recording::PLAYBACK).await?.is_empty(),
        "Discarding must remove the playback media"
    );
    driver.click(recording::START).await?;
    audio_probes::wait_for_recorder_phase(driver, "recording").await?;
    audio_probes::wait_for_capture_data(driver, discarded.bytes).await?;
    driver.click(recording::STOP).await?;
    audio_probes::wait_for_recorder_phase(driver, "ready").await?;
    let counts = audio_probes::capture_counts(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(counts.requests, 2, "Retry must reacquire the microphone");
    zipeek_e2e::e2e_ensure!(
        counts.all_tracks_released(),
        "Retry must release every media track: acquired={}, stopped={}",
        counts.acquired,
        counts.stopped
    );
    let retry_url = driver
        .query_single(recording::PLAYBACK)
        .await?
        .attr("src")
        .await?
        .unwrap_or_default();
    let first_id = speaking::instance_id(driver).await?;
    driver.click(&format!("{}:not([disabled])", speaking::CONTINUE)).await?;
    // The outgoing round can stay mounted during animation; wait for the new word.
    driver.query_single(&format!("{}:not([data-exercise-instance='{}'])", speaking::TARGET, first_id)).await?;
    driver.query_single(recording::INITIALIZED).await?;
    let after_target_change = audio_probes::capture_counts(driver).await?;
    zipeek_e2e::e2e_ensure!(
        after_target_change.revoked_url(&retry_url),
        "Changing the speaking target must revoke the previous playback URL"
    );
    zipeek_e2e::e2e_ensure!(
        driver.find_all_css(recording::PLAYBACK).await?.is_empty(),
        "Changing the speaking target must remove the old playback element"
    );
    ctx.checkpoint("speaking-recording-retry").await?;
    Ok(())
}

#[tokio::test]
async fn speaking_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "speaking-endless-launch",
            speaking_compact_prompt_and_endless_launch,
        )
        .await?;
    harness
        .run(
            "speaking-microphone-denied-retry",
            denied_microphone_can_retry,
        )
        .await?;
    harness
        .run(
            "speaking-recording-stop-discard-retry",
            recording_capture_stop_playback_discard,
        )
        .await?;
    harness.finish().await
}
