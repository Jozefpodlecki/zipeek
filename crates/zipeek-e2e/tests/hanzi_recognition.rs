use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::page_objects::{audio_probes, browser, vocabulary};
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind};

async fn recognition_uses_explicit_submission_and_verified_results(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    vocabulary::create_word_set(&ctx, "Recognition vocabulary", &[]).await?;
    ctx.configure_ai_fixture("success").await?;
    browser::set_local_storage(&ctx.driver, "zipeek.ai.base_url.v1", &ctx.ai_url).await?;
    browser::set_local_storage(&ctx.driver, "zipeek.ai.model.v1", "fixture-model").await?;
    ctx.open_route("/hanzi-studio/recognize").await?;
    ctx.driver
        .query_single("[data-component='recognize-hanzi-page']")
        .await?;
    ctx.driver.query_single("[data-recognition-layout]").await?;
    ctx.driver.query_single("[data-studio-select='recognize'][aria-current='page']").await?;
    ctx.driver.query_single("button[aria-label='Upload an image']").await?;
    ctx.driver.query_single("button[data-recognition-strokes][aria-label='Recognize strokes']").await?;
    ctx.driver.query_single("button[data-recognition-submit][aria-label='Recognize with AI']").await?;
    ctx.driver
        .query_single("[data-recognition-results]")
        .await?;
    zipeek_e2e::e2e_ensure!(
        ctx.driver
            .find_all_css("[data-recognition-results] article")
            .await?
            .is_empty(),
        "Recognition must not fabricate candidates before submission"
    );
    ctx.driver
        .find_css("[data-recognition-canvas]")
        .await?
        .click()
        .await?;
    ctx.driver
        .find_css("button[data-recognition-submit]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-recognition-results] article")
        .await?;
    ctx.assert_ai_request_kind("hanzi-recognition").await?;
    let page = ctx
        .driver
        .find_css("[data-recognition-results]")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(
        page.contains("汉"),
        "Missing fixture recognition result: {page}"
    );
    let before = audio_probes::speech_events(&ctx.driver).await?;
    ctx.driver
        .query_single("[data-recognition-candidate] [data-listen]")
        .await?
        .click()
        .await?;
    let after = audio_probes::speech_events(&ctx.driver).await?;
    let before_plays = audio_probes::mandarin_speaks(&before);
    let after_plays = audio_probes::mandarin_speaks(&after);
    zipeek_e2e::e2e_ensure_eq!(after_plays.len(), before_plays.len() + 1);
    zipeek_e2e::e2e_ensure_eq!(after_plays.last().copied(), Some("汉"));
    let writing_link = ctx
        .driver
        .query_single("[data-recognition-candidate] a[aria-label='Practise writing 汉']")
        .await?;
    let href = writing_link
        .attr("href")
        .await?
        .ok_or("Recognition word has no writing link")?;
    let (_, raw_word_id) = href
        .split_once("#/hanzi-studio?word_id=")
        .ok_or("Recognition writing link has no dictionary identity")?;
    let word_id = raw_word_id
        .parse::<i64>()
        .map_err(|error| format!("Invalid recognition word identity: {error}"))?;
    ctx.driver
        .query_single("[data-recognition-candidate] button[aria-label='Save to Recognition vocabulary'][aria-pressed='false']")
        .await?
        .click()
        .await?;
    let remove = ctx.driver
        .query_single("[data-recognition-candidate] button[aria-label='Remove from Recognition vocabulary'][aria-pressed='true']")
        .await?;
    let saved = browser::saved_word_sets(&ctx.driver).await?;
    zipeek_e2e::e2e_ensure!(
        saved.iter().any(|set| {
            set["name"] == "Recognition vocabulary"
                && set["word_ids"].as_array().is_some_and(|ids| {
                    ids.len() == 1 && ids[0].as_i64() == Some(word_id)
                })
        }),
        "Recognition must save the verified dictionary identity through the shared Word Set context"
    );
    remove.click().await?;
    ctx.driver
        .query_single("[data-recognition-candidate] button[aria-label='Save to Recognition vocabulary'][aria-pressed='false']")
        .await?;
    let saved = browser::saved_word_sets(&ctx.driver).await?;
    zipeek_e2e::e2e_ensure!(
        saved.iter().any(|set| {
            set["name"] == "Recognition vocabulary"
                && set["word_ids"].as_array().is_some_and(Vec::is_empty)
        }),
        "Recognition removal must persist through the same Word Set context"
    );
    ctx.driver
        .find_css("button[aria-label='Clear drawing or image']")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(
        ctx.driver
            .find_all_css("[data-recognition-results] article")
            .await?
            .is_empty(),
        "Clear must discard recognition results"
    );
    ctx.checkpoint("recognition-cleared").await?;
    Ok(())
}

#[tokio::test]
async fn hanzi_recognition() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "hanzi-recognition-explicit-submission",
            recognition_uses_explicit_submission_and_verified_results,
        )
        .await?;
    harness.finish().await
}
