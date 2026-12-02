use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn browser_speech_configuration(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings?section=speech").await?;
    let panel = driver.query_single("[data-settings-speech]").await?;
    let text = panel.text().await?;
    zipeek_e2e::e2e_ensure!(text.contains("Speech"));
    zipeek_e2e::e2e_ensure!(text.contains("Browser microphone"));
    zipeek_e2e::e2e_ensure!(text.contains("Local Mandarin microphone"));
    driver
        .query_single("[data-speech-provider='browser']")
        .await?;
    driver
        .query_single("[data-speech-provider='local']")
        .await?;
    driver
        .query_single("[data-speech-subtab=playback]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-speech-test-tts] svg").await?;
    let text = driver
        .query_single("[data-settings-speech]")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(text.contains("今天天气晴朗。"));
    driver
        .query_single("[data-speech-test-tts][aria-label=\"Play sample\"]")
        .await?;
    driver.query_single("[data-speech-tts-status]").await?;
    driver
        .query_single("[data-speech-subtab=diagnostics]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-speech-test-stt] svg").await?;
    driver
        .query_single("[data-speech-test-stt][aria-label=\"Start speaking\"]")
        .await?;
    driver.query_single("[data-speech-stt-status]").await?;
    driver
        .query_single("[data-speech-test-stt]:not([disabled])")
        .await?;
    let text = driver
        .query_single("[data-settings-speech]")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(!text.contains("Local Mandarin WAV played"));
    zipeek_e2e::e2e_ensure!(!text.contains("JsValue("));
    Ok(())
}

#[tokio::test]
async fn browser_speech_settings_only_offer_working_providers() -> HarnessResult<()> {
    let kind = if std::env::var_os("ZIPEEK_E2E_MAINTENANCE_PAGES").is_some() {
        SuiteKind::Pages
    } else {
        SuiteKind::Root
    };
    let mut harness = Harness::start(kind).await?;
    let result = harness
        .run("speech_settings", browser_speech_configuration)
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
