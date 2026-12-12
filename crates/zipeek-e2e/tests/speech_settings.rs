use zipeek_e2e::{
    HarnessResult, ScenarioContext, SuiteKind,
    page_objects::{WebDriverActions, WebElementQueryActions},
};

async fn browser_speech_configuration(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings?section=speech").await?;
    let panel = driver.query_single("[data-settings-speech]").await?;
    let text = panel.text().await?;
    zipeek_e2e::e2e_ensure!(text.contains("Speech"));
    zipeek_e2e::e2e_ensure!(text.contains("Pronunciation"));
    zipeek_e2e::e2e_ensure!(text.contains("Speech recognition"));
    driver
        .query_single("[data-speech-preference='tts'][data-speech-provider='automatic']")
        .await?;
    driver
        .query_single("[data-speech-preference='tts'][data-speech-provider='browser']")
        .await?;
    driver
        .query_single("[data-speech-preference='stt'][data-speech-provider='local']")
        .await?;
    driver.click("[data-speech-subtab=cache]").await?;
    driver.query_single("[data-speech-cache]").await?;
    driver
        .query_single("[data-speech-cache-refresh][aria-label='Refresh cache'] svg")
        .await?;
    driver.query_single("[data-speech-cache-offline], [data-speech-cache-disabled], [data-speech-cache-failure], [data-speech-cache-ready]").await?;
    let cache_text = driver
        .query_single("[data-speech-cache]")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(!cache_text.contains("os error"));
    zipeek_e2e::e2e_ensure!(!cache_text.contains("SHA-256"));
    zipeek_e2e::e2e_ensure!(!cache_text.contains("JsValue("));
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

async fn independent_preferences_persist(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings?section=speech").await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=local]")
        .await?
        .click()
        .await?;
    driver
        .query_single(
            "[data-speech-preference=stt][data-speech-provider=browser][aria-pressed=true]",
        )
        .await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=recorded]")
        .await?
        .click()
        .await?;
    driver.refresh().await?;
    driver
        .query_single(
            "[data-speech-preference=tts][data-speech-provider=recorded][aria-pressed=true]",
        )
        .await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=recorded] svg")
        .await?;
    driver.click("[data-speech-subtab=recorded-audio]").await?;
    driver.query_single("[data-recorded-audio-check]").await?;
    driver.click("[data-speech-subtab=provider]").await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=local]")
        .await?
        .click()
        .await?;
    driver.refresh().await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=local][aria-pressed=true]")
        .await?;
    driver
        .query_single(
            "[data-speech-preference=stt][data-speech-provider=browser][aria-pressed=true]",
        )
        .await?;
    driver
        .query_single("[data-speech-preference=stt][data-speech-provider=local]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=browser]")
        .await?
        .click()
        .await?;
    driver.refresh().await?;
    driver
        .query_single(
            "[data-speech-preference=tts][data-speech-provider=browser][aria-pressed=true]",
        )
        .await?;
    driver
        .query_single("[data-speech-preference=stt][data-speech-provider=local][aria-pressed=true]")
        .await?;
    let checked = driver.execute("const p = JSON.parse(localStorage.getItem('zipeek.preferences.v1')); return p.tts_provider === 'browser' && p.stt_provider === 'local';", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(checked);
    ctx.checkpoint("independent-speech-preferences-persisted")
        .await?;
    Ok(())
}

async fn automatic_fallback_preserves_preferences_and_cancels_on_navigation(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/settings/speech_provider.js"
    ))
    .await?;
    driver.refresh().await?;
    ctx.open_route("/settings?section=speech").await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=recorded]")
        .await?
        .click()
        .await?;
    driver.click("[data-speech-subtab=recorded-audio]").await?;
    driver
        .query_with_text("[data-recorded-audio-status]", "Not checked")
        .await?;
    driver
        .query_single("[data-recorded-audio-check]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-recorded-audio-status]", "Audio assets unavailable")
        .await?;
    driver.click("[data-speech-subtab=provider]").await?;
    driver
        .query_single("[data-speech-preference=tts][data-speech-provider=local]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-preference=stt][data-speech-provider=local]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-subtab=playback]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-tts]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-tts][aria-label='Play sample']")
        .await?;
    driver
        .query_single("[data-speech-actual-source=browser]")
        .await?;
    let spoken = driver
        .execute("return speechFixture.spoken.length;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(spoken, 1);
    driver
        .query_single("[data-speech-subtab=diagnostics]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-speech-stt-status]", "\u{4f60}\u{597d}")
        .await?;
    let preserved = driver.execute("const p = JSON.parse(localStorage.getItem('zipeek.preferences.v1')); return p.tts_provider === 'local' && p.stt_provider === 'local' && !document.body.innerText.includes('Speech fallback');", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(preserved);
    driver
        .execute("speechFixture.finish = false;", vec![])
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-stt][disabled]")
        .await?;
    ctx.open_route("/browse").await?;
    let cleaned = driver.execute("return speechFixture.active.onresult === null && speechFixture.active.onerror === null && speechFixture.active.onend === null && speechFixture.cancelled >= 2;", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        cleaned,
        "Navigation must abort recognition and detach its handlers"
    );
    ctx.open_route("/settings?section=speech").await?;
    driver
        .execute("window.SpeechRecognition = undefined;", vec![])
        .await?;
    driver
        .query_single("[data-speech-subtab=diagnostics]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text(
            "[data-speech-stt-status]",
            "No speech provider is available for microphone recognition",
        )
        .await?;
    ctx.checkpoint("speech-fallback-and-cancellation").await?;
    Ok(())
}

async fn prefixed_recognition_uses_typed_configuration_results_and_errors(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/settings/speech_provider.js"
    ))
    .await?;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/settings/prefixed_recognition.js"
    ))
    .await?;
    driver.refresh().await?;
    ctx.open_route("/settings?section=speech").await?;
    driver
        .query_single("[data-speech-subtab=diagnostics]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-speech-stt-status]", "\u{4f60}\u{597d}")
        .await?;
    let configured = driver.execute("return window.SpeechRecognition === undefined && typeof window.webkitSpeechRecognition === 'function' && speechFixture.active.lang === 'zh-CN' && speechFixture.active.interimResults === false && speechFixture.active.continuous === false && speechFixture.recognitions === 1 && speechFixture.active.onresult === null;", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        configured,
        "The prefixed-only recognizer must use typed configuration and settle once before handler cleanup"
    );
    driver
        .execute(
            "speechFixture.duplicateEvents = false; speechFixture.error = 'not-allowed';",
            vec![],
        )
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text(
            "[data-speech-stt-status]",
            "Microphone permission was denied",
        )
        .await?;
    driver
        .execute("speechFixture.error = 'network';", vec![])
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text(
            "[data-speech-stt-status]",
            "Browser speech recognition failed: Network",
        )
        .await?;
    driver
        .execute("speechFixture.throwOnStart = true;", vec![])
        .await?;
    driver
        .query_single("[data-speech-test-stt]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text(
            "[data-speech-stt-status]",
            "Microphone permission was denied",
        )
        .await?;
    ctx.checkpoint("prefixed-typed-recognition-and-permission-errors")
        .await?;
    Ok(())
}

async fn playback_lifecycle_waits_for_completion_and_supports_cancellation(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/settings/speech_provider.js"
    ))
    .await?;
    driver.refresh().await?;
    ctx.open_route("/settings?section=speech").await?;
    driver
        .execute("speechFixture.finishPlayback = false;", vec![])
        .await?;
    driver
        .query_single("[data-speech-subtab=playback]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-speech-test-tts][aria-label='Play sample']")
        .await?
        .click()
        .await?;
    let stop = driver
        .query_single("[data-speech-test-tts][aria-label='Stop']")
        .await?;
    driver
        .query_single("[data-speech-subtab=diagnostics][disabled]")
        .await?;
    let started = driver
        .execute("return speechFixture.spoken.length;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(started, 1);
    driver
        .execute(
            "window.cancelledUtterance = speechFixture.utterance;",
            vec![],
        )
        .await?;
    stop.click().await?;
    let play = driver
        .query_single("[data-speech-test-tts][aria-label='Play sample']")
        .await?;
    let detached = driver
        .execute("return cancelledUtterance.onstart === null && cancelledUtterance.onend === null && cancelledUtterance.onerror === null;", vec![])
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        detached,
        "Cancelled playback must detach every event handler"
    );
    let cancelled = driver
        .execute("return speechFixture.playbackCancelled;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(cancelled, 1);
    play.click().await?;
    driver
        .query_single("[data-speech-test-tts][aria-label='Stop']")
        .await?;
    driver
        .execute("speechFixture.completePlayback();", vec![])
        .await?;
    driver
        .query_single("[data-speech-test-tts][aria-label='Play sample']")
        .await?;
    driver
        .query_single("[data-speech-subtab=diagnostics]:not([disabled])")
        .await?;
    let spoken = driver
        .execute("return speechFixture.spoken.length;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(spoken, 2);
    ctx.checkpoint("speech-playback-completion-and-cancellation")
        .await?;
    Ok(())
}

async fn recorded_audio_lookup_paginates_without_loading_archive(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/settings/recorded_audio_index.js"
    ))
    .await?;
    driver.refresh().await?;
    ctx.open_route("/settings?section=speech").await?;
    driver.click("[data-speech-subtab=recorded-audio]").await?;
    driver
        .query_single("[data-recorded-audio-inspector]")
        .await?;
    driver
        .query_single("[data-recording-search]")
        .await?
        .send_keys("流浪")
        .await?;
    driver
        .query_with_text("[aria-label='Recording pages']", "1 / 2")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-recording-result]").await?.len(),
        5
    );
    driver.click("[aria-label='Next page']").await?;
    driver
        .query_with_text("[aria-label='Recording pages']", "2 / 2")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-recording-result]").await?.len(),
        1
    );
    driver.click("[aria-label='Clear search']").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-recording-result]")
            .await?
            .is_empty()
    );
    driver
        .query_single("[data-recording-search]")
        .await?
        .send_keys("liu2lang4han4")
        .await?;
    driver
        .query_with_text("[data-recording-result]", "流浪汉")
        .await?;
    let requests = driver
        .execute("return recordedIndexFixture.archiveRequests;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(requests, 0);
    driver
        .query_first("[data-recording-result]")
        .await?
        .query_single("[data-recording-details]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-recording-result] dl", "Archive offset")
        .await?;
    driver
        .query_single("[aria-label='Retry metadata decoding']")
        .await?;
    let requests = driver
        .execute("return recordedIndexFixture.archiveRequests;", vec![])
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(requests, 1);
    Ok(())
}

fn scenarios() -> Vec<zipeek_e2e::ScenarioCase> {
    vec![
        zipeek_e2e::ScenarioCase::new(
            "recorded_audio_lookup",
            recorded_audio_lookup_paginates_without_loading_archive,
        ),
        zipeek_e2e::ScenarioCase::new(
            "speech_playback_lifecycle",
            playback_lifecycle_waits_for_completion_and_supports_cancellation,
        ),
        zipeek_e2e::ScenarioCase::new(
            "prefixed_typed_recognition",
            prefixed_recognition_uses_typed_configuration_results_and_errors,
        ),
        zipeek_e2e::ScenarioCase::new("speech_settings", browser_speech_configuration),
        zipeek_e2e::ScenarioCase::new(
            "independent_speech_preferences",
            independent_preferences_persist,
        ),
        zipeek_e2e::ScenarioCase::new(
            "speech_fallback_cancellation",
            automatic_fallback_preserves_preferences_and_cancels_on_navigation,
        ),
    ]
}

#[tokio::test]
async fn speech_settings_root() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn speech_settings_pages() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Pages, scenarios()).await
}
