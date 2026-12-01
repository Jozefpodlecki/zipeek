#[path = "translation_realtime/backend.rs"]
mod backend;

use std::sync::atomic::Ordering;

use backend::Behavior;
use zipeek_ai_core::GenerationFormat;
use zipeek_e2e::learner::TranslationPage;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::{AppRoute, Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure};

async fn select_answer(
    context: &ScenarioContext,
    backend: &backend::TranslationBackend,
) -> HarnessResult<()> {
    let page = TranslationPage::new(context);
    let observation = page.observe().await?;
    let expected = match observation.target_language.as_str() {
        "en" => "I study this word.".to_owned(),
        "zh" => backend
            .first_chinese
            .lock()
            .unwrap()
            .clone()
            .ok_or("Fixture has no generated sentence")?,
        _ => return Err("Unexpected target language".into()),
    };
    for tile in observation.tiles_for_answer(&expected)? {
        page.select_tile(tile).await?;
    }
    Ok(())
}

async fn assert_no_score(context: &ScenarioContext) -> HarnessResult<()> {
    let unscored = context.driver.execute(
        "const sessions=Object.keys(localStorage).filter(k=>k.startsWith('zipeek.practice.session.v1.')).map(k=>JSON.parse(localStorage.getItem(k)));return sessions.length===1 && sessions.every(s=>s.current===0 && s.steps.length===5 && s.steps.every(t=>t.outcome===null));",
        vec![],
    ).await?.convert::<bool>()?;
    e2e_ensure!(
        unscored,
        "Abandoned or invalid translation must not record a score"
    );
    Ok(())
}

async fn success(context: ScenarioContext, direction: &str) -> HarnessResult<()> {
    let (server, backend) = backend::start(&context, Behavior::Success).await?;
    let result = async {
        let page = TranslationPage::new(&context);
        page.configure_endpoint("local-gguf", &format!("{}/v1/", server.url()))
            .await?;
        page.open_from_practice(direction).await?;
        page.generate().await?;
        select_answer(&context, &backend).await?;
        e2e_ensure!(
            page.check().await? == "correct",
            "Canonical answer should be correct"
        );
        context.checkpoint("local-ai-websocket-feedback").await?;
        page.continue_after_feedback().await?;
        page.wait_for_practice_progress(2).await?;
        let persisted = context.driver.execute(
            "const key=Object.keys(localStorage).find(k=>k.startsWith('zipeek.practice.session.v1.'));return JSON.parse(localStorage.getItem(key));",
            vec![],
        ).await?.convert::<serde_json::Value>()?;
        e2e_ensure!(persisted["current"] == 1
            && persisted["steps"][0]["outcome"]["assessed"]["verdict"] == "correct"
            && persisted["steps"][0]["outcome"]["assessed"]["attempts"] == 1,
            "Continue must persist the first assessed outcome: {persisted}");
        let formats = backend.formats.lock().unwrap().clone();
        e2e_ensure!(
            formats.contains(&GenerationFormat::SentencePair),
            "Server must receive typed sentence generation"
        );
        e2e_ensure!(
            formats.contains(&GenerationFormat::TranslationEvaluation),
            "Server must receive typed evaluation"
        );
        let sockets = context
            .driver
            .execute(
                "return window.localAiSockets.map(socket=>socket.url);",
                vec![],
            )
            .await?
            .convert::<Vec<String>>()?;
        e2e_ensure!(
            sockets.len() >= 2 && sockets.iter().all(|url| url.ends_with("/v1/realtime")),
            "Generation and evaluation must use real WebSockets: {sockets:?}"
        );
        let binary = context.driver.execute(
            "return window.localAiMessages.length>0 && window.localAiMessages.every(message=>message.binary);",
            vec![],
        ).await?.convert::<bool>()?;
        e2e_ensure!(binary, "Realtime responses must use binary Postcard frames");
        context
            .driver
            .execute("window.location.hash='#/browse';", vec![])
            .await?;
        Ok(())
    }
    .await;
    let cleanup = backend::stop(&context, server).await;
    result.and(cleanup)
}

async fn malformed(context: ScenarioContext) -> HarnessResult<()> {
    let (server, _) = backend::start(&context, Behavior::MalformedSentence).await?;
    let result = async {
        let page = TranslationPage::new(&context);
        page.configure_endpoint("local-gguf", &format!("{}/v1/", server.url()))
            .await?;
        page.open_from_practice("zh-to-en").await?;
        context
            .driver
            .query_single("[data-practice-generation-error]")
            .await?;
        e2e_ensure!(
            context
                .driver
                .find_all_css("[data-generated-translation]")
                .await?
                .is_empty(),
            "Invalid model output must not create tiles"
        );
        assert_no_score(&context).await?;
        context.checkpoint("local-ai-invalid-sentence").await?;
        context
            .navigate_in_app(AppRoute::from_deep_link("/browse")?)
            .await?;
        Ok(())
    }
    .await;
    let cleanup = backend::stop(&context, server).await;
    result.and(cleanup)
}

async fn evaluation_recovery(
    context: ScenarioContext,
    behavior: Behavior,
    navigate: bool,
) -> HarnessResult<()> {
    let (server, backend) = backend::start(&context, behavior).await?;
    let result = async {
        let page = TranslationPage::new(&context);
        page.configure_endpoint("local-gguf", &format!("{}/v1/", server.url())).await?;
        page.open_from_practice("zh-to-en").await?;
        page.generate().await?;
        select_answer(&context, &backend).await?;
        if matches!(behavior, Behavior::TimeoutEvaluation) {
            context.driver.execute(
                "window.originalAiTimeout=window.setTimeout;window.setTimeout=(callback,delay,...args)=>window.originalAiTimeout(callback,delay===120000?500:delay,...args);",
                vec![],
            ).await?;
        }
        context.driver.find_css("[data-generated-translation-submit]:not([disabled])").await?.click().await?;
        backend.wait_for(&backend.evaluations, 1).await?;
        match behavior {
            Behavior::SlowFirstEvaluation | Behavior::DisconnectEvaluation | Behavior::TimeoutEvaluation => {
                if matches!(behavior, Behavior::DisconnectEvaluation) {
                    context.driver.execute("window.localAiSockets.filter(socket=>socket.readyState===WebSocket.OPEN).forEach(socket=>socket.close());", vec![]).await?;
                    context.driver.query_single("[data-generated-translation-error]").await?;
                } else if matches!(behavior, Behavior::TimeoutEvaluation) {
                    let alert = context.driver.query_single("[data-generated-translation-error]").await?;
                    e2e_ensure!(alert.text().await?.contains("timed out"), "Deadline must produce a retryable timeout error");
                    context.driver.execute("window.setTimeout=window.originalAiTimeout;", vec![]).await?;
                } else if navigate {
                    context.navigate_in_app(AppRoute::from_deep_link("/browse")?).await?;
                } else {
                    context.driver.find_css("[data-generated-translation] button[aria-label='Cancel evaluation']").await?.click().await?;
                }
                backend.wait_for(&backend.cancelled, 1).await?;
                e2e_ensure!(backend.cancelled.load(Ordering::SeqCst) >= 1, "Server must observe transport cancellation");
            }
            Behavior::FailFirstEvaluation => {
                context.driver.query_single("[data-generated-translation-error]").await?;
            }
            _ => return Err("Invalid recovery behavior".into()),
        }
        assert_no_score(&context).await?;
        if !navigate {
            if matches!(behavior, Behavior::SlowFirstEvaluation) {
                select_answer(&context, &backend).await?;
            }
            e2e_ensure!(page.check().await? == "correct", "Evaluation must recover on a new connection");
            e2e_ensure!(backend.evaluations.load(Ordering::SeqCst) == 2, "Retry must reach the actual server");
        }
        context.checkpoint("local-ai-recovery").await?;
        context.navigate_in_app(AppRoute::from_deep_link("/browse")?).await?;
        Ok(())
    }.await;
    let cleanup = backend::stop(&context, server).await;
    result.and(cleanup)
}

async fn run_suite(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run("realtime_translation_zh_to_en", |context| {
            success(context, "zh-to-en")
        })
        .await?;
    harness
        .run("realtime_translation_en_to_zh", |context| {
            success(context, "en-to-zh")
        })
        .await?;
    harness
        .run("realtime_translation_malformed", malformed)
        .await?;
    harness
        .run("realtime_translation_retry", |context| {
            evaluation_recovery(context, Behavior::FailFirstEvaluation, false)
        })
        .await?;
    harness
        .run("realtime_translation_cancel", |context| {
            evaluation_recovery(context, Behavior::SlowFirstEvaluation, false)
        })
        .await?;
    harness
        .run("realtime_translation_navigation", |context| {
            evaluation_recovery(context, Behavior::SlowFirstEvaluation, true)
        })
        .await?;
    harness
        .run("realtime_translation_disconnect", |context| {
            evaluation_recovery(context, Behavior::DisconnectEvaluation, false)
        })
        .await?;
    harness
        .run("realtime_translation_timeout", |context| {
            evaluation_recovery(context, Behavior::TimeoutEvaluation, false)
        })
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn root_realtime_translation() -> HarnessResult<()> {
    run_suite(SuiteKind::Root).await
}

#[tokio::test]
async fn pages_realtime_translation() -> HarnessResult<()> {
    run_suite(SuiteKind::Pages).await
}
