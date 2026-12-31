#[path = "support/pronunciation_service.rs"]
mod pronunciation_service;

use pronunciation_service::PronunciationService;
use serde_json::{Value, json};
use std::net::{Ipv4Addr, SocketAddr};
use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    js_scripts::chinese_input,
    page_objects::{
        WebDriverActions, audio_probes, database,
        practice_setup::{ExerciseId, PracticeSetup, VocabularyPreset},
        selectors::speaking as recording,
        session, speaking, vocabulary,
    },
};
use zipeek_static_server::{ServerConfig, StaticServer};

const REPORT: &str = "[data-component='pronunciation-assessment']";
const RETRY: &str = "button[aria-label='Compare pronunciation again']:not(:disabled)";

async fn prepare(
    mut ctx: ScenarioContext,
    base: String,
    endpoint: String,
) -> HarnessResult<ScenarioContext> {
    let preferences = ctx
        .driver
        .execute(
            "return JSON.parse(localStorage.getItem('zipeek.preferences.v1'));",
            vec![],
        )
        .await?
        .convert::<Value>()?;
    let script = include_str!("../fixtures/browser_probes/speech/assessment_fixture.js")
        .replace("__PREFERENCES__", &preferences.to_string())
        .replace("__ENDPOINT__", &json!(endpoint).to_string());
    ctx.add_init_script(&script).await?;
    ctx.base_url = base;
    ctx.driver.goto(format!("{}/", ctx.base_url)).await?;
    database::enter_application(&ctx.driver).await?;
    database::wait_ready(&ctx.driver).await?;
    let set =
        vocabulary::create_word_set(&ctx, "Pronunciation target", &vocabulary::FAMILIAR_NOUNS)
            .await?;
    let setup = PracticeSetup::new(&ctx);
    setup.choose_only(ExerciseId::Speaking).await?;
    setup.configure().await?;
    setup
        .start_with_vocabulary(
            speaking::TARGET,
            &VocabularyPreset::WordSet {
                reference: set.reference,
            },
        )
        .await?;
    ctx.driver
        .query_single("[data-practice-exercise-transition][data-state='ready']")
        .await?;
    ctx.driver.query_single(recording::INITIALIZED).await?;
    let target = ctx
        .driver
        .query_single(&format!("{} [lang='zh-Hans']", speaking::TARGET))
        .await?
        .text()
        .await?;
    e2e_ensure!(
        set.headwords.contains(&target),
        "Speaking must use the named fixture vocabulary"
    );
    e2e_ensure!(audio_probes::install_capture_probe(&ctx.driver).await?);
    Ok(ctx)
}

async fn record(ctx: &ScenarioContext, amplitude: f64) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .execute(
            "pronunciationFixture.amplitude = arguments[0];",
            vec![amplitude.into()],
        )
        .await?;
    driver
        .query(By::Css(&format!(
            "[data-practice-exercise-transition][data-state='ready'] {}:not(:disabled)",
            recording::START
        )))
        .and_displayed()
        .single()
        .await?
        .click()
        .await?;
    audio_probes::wait_for_recorder_phase(driver, "recording").await?;
    e2e_ensure!(
        driver
            .execute_async(
                include_str!("../fixtures/browser_probes/speech/capture_duration.js"),
                vec![]
            )
            .await?
            .convert::<bool>()?
    );
    audio_probes::wait_for_capture_data(driver, 0).await?;
    driver.click(recording::STOP).await?;
    audio_probes::wait_for_recorder_phase(driver, "ready").await?;
    driver.query_single(RETRY).await?;
    e2e_ensure!(
        audio_probes::capture_counts(driver)
            .await?
            .all_tracks_released()
    );
    Ok(())
}

async fn mode(driver: &WebDriver, value: &str) -> HarnessResult<()> {
    driver
        .execute(
            "pronunciationFixture.mode = arguments[0];",
            vec![value.into()],
        )
        .await?;
    Ok(())
}

async fn report_contains(driver: &WebDriver, text: &str) -> HarnessResult<()> {
    driver
        .query(By::Css(REPORT))
        .with_text(thirtyfour::stringmatch::StringMatch::new(text).partial())
        .single()
        .await?;
    Ok(())
}

async fn comparison_and_retry(ctx: &ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    record(ctx, 0.12).await?;
    driver
        .query_single(&format!("{REPORT} [data-syllable='0']"))
        .await?;
    report_contains(driver, "practice hints, not correctness judgments").await?;
    e2e_ensure_eq!(session::current_position(driver).await?, 0);
    ctx.checkpoint("pronunciation-real-reference-comparison")
        .await?;
    let comparisons = driver.execute("return pronunciationFixture.requests.filter(x => x.path.endsWith('pronunciation-assessment')).length;", vec![]).await?.convert::<u64>()?;
    mode(driver, "wrong").await?;
    driver.click(RETRY).await?;
    report_contains(driver, "Recognized words differ").await?;
    e2e_ensure!(
        driver
            .find_all_css(&format!("{REPORT} [data-syllable]"))
            .await?
            .is_empty()
    );
    e2e_ensure_eq!(driver.execute("return pronunciationFixture.requests.filter(x => x.path.endsWith('pronunciation-assessment')).length;", vec![]).await?.convert::<u64>()?, comparisons);
    mode(driver, "error").await?;
    driver.click(RETRY).await?;
    report_contains(driver, "Controlled assessment failure").await?;
    e2e_ensure!(
        driver
            .find_all_css(&format!("{REPORT} [data-syllable]"))
            .await?
            .is_empty()
    );
    mode(driver, "malformed").await?;
    driver.click(RETRY).await?;
    report_contains(driver, "Invalid pronunciation response").await?;
    mode(driver, "good").await?;
    driver.click(RETRY).await?;
    driver
        .query_single(&format!("{REPORT} [data-syllable='0']"))
        .await?;
    e2e_ensure_eq!(session::current_position(driver).await?, 0);
    let requests = driver
        .execute("return pronunciationFixture.requests;", vec![])
        .await?
        .convert::<Vec<Value>>()?;
    e2e_ensure!(
        requests
            .iter()
            .filter(|entry| entry["path"] == "/v1/pronunciation-assessment")
            .all(
                |entry| entry["bytes"].as_u64().is_some_and(|bytes| bytes > 1000)
                    && entry["contentType"] == "application/octet-stream"
            )
    );
    driver
        .click(&format!("{}:not(:disabled)", speaking::CONTINUE))
        .await?;
    driver
        .query_single("[data-practice-exercise-frame][aria-label='Exercise 2 of 5']")
        .await?;
    let outcome = driver
        .execute(chinese_input::COMPLETED_OUTCOME, vec![])
        .await?
        .convert::<Value>()?;
    e2e_ensure_eq!(outcome, json!("completed"));
    e2e_ensure!(driver.find_all_css(REPORT).await?.is_empty());
    e2e_ensure!(driver.find_all_css(recording::PLAYBACK).await?.is_empty());
    ctx.checkpoint("pronunciation-retry-and-ungraded-continuation")
        .await
}

async fn quiet_and_cancellation(ctx: &ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    record(ctx, 0.0).await?;
    report_contains(driver, "Recording is too quiet").await?;
    e2e_ensure!(
        driver
            .find_all_css(&format!("{REPORT} [data-syllable]"))
            .await?
            .is_empty()
    );
    e2e_ensure_eq!(session::current_position(driver).await?, 1);
    driver
        .query_single(&format!("{}:not(:disabled)", speaking::CONTINUE))
        .await?;
    ctx.checkpoint("pronunciation-quiet-abstention").await?;
    driver
        .execute("pronunciationFixture.paused = true;", vec![])
        .await?;
    driver.click(RETRY).await?;
    let paused = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/speech/wait_pending.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(paused);
    driver
        .query_single(&format!("{}:disabled", speaking::CONTINUE))
        .await?;
    ctx.open_route("/hanzi-studio").await?;
    let cancelled = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/speech/wait_cancelled.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(
        cancelled,
        "Leaving the round must abort the outstanding assessment request"
    );
    e2e_ensure!(driver.find_all_css(REPORT).await?.is_empty());
    e2e_ensure!(
        audio_probes::capture_counts(driver)
            .await?
            .all_tracks_released()
    );
    ctx.checkpoint("pronunciation-navigation-cancels-assessment")
        .await
}

#[tokio::test]
async fn pronunciation_browser_and_native_comparison() -> HarnessResult<()> {
    let service = PronunciationService::start().await?;
    let result = async {
        let mut failures = Vec::new();
        for (kind, prefix) in [(SuiteKind::Root, ""), (SuiteKind::Pages, "/zipeek")] {
            let mut harness = Harness::start(kind).await?;
            let static_server = StaticServer::run(ServerConfig {
                root: harness.artifacts.join("dist"),
                address: SocketAddr::from((Ipv4Addr::LOCALHOST, 1420)),
                base_path: format!("{prefix}/"),
            })
            .await?;
            let base = format!("{}{prefix}", static_server.url());
            let endpoint = service.endpoint().to_owned();
            let journey = harness
                .run("pronunciation-lifecycle", move |ctx| async move {
                    let ctx = prepare(ctx, base, endpoint).await?;
                    ctx.checkpoint("pronunciation-ready-to-record").await?;
                    comparison_and_retry(&ctx).await?;
                    quiet_and_cancellation(&ctx).await
                })
                .await;
            let browser_cleanup = harness.finish().await;
            let static_cleanup = static_server.stop().await.map_err(Into::into);
            if let Err(error) = journey.and(browser_cleanup).and(static_cleanup) {
                failures.push(format!(
                    "{}: {error}",
                    if prefix.is_empty() { "root" } else { "pages" }
                ));
            }
        }
        if !failures.is_empty() {
            return Err(failures.join("\n").into());
        }
        e2e_ensure!(
            service.comparison_count() >= 6,
            "The real native comparison endpoint must process both base-path journeys"
        );
        Ok(())
    }
    .await;
    let cleanup = service.stop().await;
    result.and(cleanup)
}
