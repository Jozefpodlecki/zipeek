use zipeek_e2e::harness::FixtureClient;
use zipeek_e2e::{
    AppRoute, ChromeDevTools, HarnessResult, ScenarioContext,
    page_objects::{WebDriverActions, WebElementQueryActions},
};

pub async fn previews_and_sentence_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse?query=%E5%94%B1K").await?;
    let card = zipeek_e2e::page_objects::browse::word_card(driver, "唱K").await?;
    zipeek_e2e::page_objects::browse::open_meanings(driver, &card).await?;
    driver
        .query_single("[data-component=browse-detail] a[href='#/browse']")
        .await?
        .click()
        .await?;
    zipeek_e2e::page_objects::browse::assert_word_visible(driver, "唱K").await?;
    let query = driver
        .query_single("[data-browse-query]")
        .await?
        .prop("value")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(query.as_deref(), Some("唱K"));
    ctx.open_route("/browse/24").await?;
    let detail = driver
        .query_single("[data-component=browse-detail]")
        .await?;
    let heading = detail.query_single("h1[lang=zh-Hans]").await?;
    zipeek_e2e::e2e_ensure_eq!(heading.text().await?, "在");
    let inside_card = driver.execute(
        "return document.querySelector('[data-component=browse-detail] a').parentElement.contains(document.querySelector('[data-component=browse-detail] article'));", vec![]
    ).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(inside_card, "Back must be inside the entry surface");
    zipeek_e2e::e2e_ensure_eq!(detail.find_all_css("[data-more-sentences]").await?.len(), 1);
    zipeek_e2e::e2e_ensure!(!detail.text().await?.contains("Generate sentences"));
    zipeek_e2e::e2e_ensure!(detail.find_all_css("[data-browse-example]").await?.len() <= 3);
    let play = driver
        .query_single("[data-stroke-character='在']:not([disabled])")
        .await?;
    play.click().await?;
    driver
        .query_single("[data-stroke-character='在'][aria-pressed=true] [data-replay-outline='0']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver.find_all_css("[data-hanzi-canvas]").await?.is_empty(),
        "Read-only previews must not mount a practice canvas"
    );
    ctx.checkpoint("browse-readonly-stroke-preview").await?;
    ChromeDevTools::new(driver).reduced_motion(true).await?;
    driver
        .query_single("[data-stroke-character='在'][aria-pressed=false]")
        .await?;
    ChromeDevTools::new(driver).reduced_motion(false).await?;
    let more = driver.query_single("[data-more-sentences]").await?;
    zipeek_e2e::e2e_ensure!(
        more.attr("href")
            .await?
            .is_some_and(|value| value.ends_with("#/sentences?mode=generate&entry_id=24"))
    );
    more.click().await?;
    let generate = driver
        .query_single("[data-component=sentence-generation]")
        .await?;
    zipeek_e2e::e2e_ensure!(generate.text().await?.contains("在"));
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-ai-stream-progress]")
            .await?
            .is_empty(),
        "Navigation must not start generation"
    );
    let requests = FixtureClient::from_ai_url(&ctx.ai_url)?.requests().await?;
    zipeek_e2e::e2e_ensure_eq!(
        requests["records"]
            .as_array()
            .ok_or("Missing fixture records")?
            .len(),
        0
    );
    ctx.checkpoint("browse-more-sentences-prefill").await?;
    ctx.open_route("/sentences?mode=generate&entry_id=0")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query_single("[data-component=sentences-page] [role=alert]")
            .await?
            .text()
            .await?
            .contains("Invalid dictionary entry ID")
    );
    ctx.open_route("/sentences?mode=generate&entry_id=24&sense_id=4294967295")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .query_single("[data-component=sentences-page] [role=alert]")
            .await?
            .text()
            .await?
            .contains("does not belong")
    );
    ctx.open_route("/browse/26").await?;
    driver
        .query_single("[data-browse-script]")
        .await?
        .click()
        .await?;
    let traditional = driver
        .query_single("[data-component=browse-detail] h1[lang=zh-Hant]")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(traditional.text().await?, "樣");
    driver.query_single("[data-stroke-character='樣']").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-stroke-character='样']")
            .await?
            .is_empty()
    );
    ctx.viewport().responsive(390, 844, true).await?;
    zipeek_e2e::e2e_ensure!(
        zipeek_e2e::page_objects::browser::no_horizontal_overflow(driver).await?
    );
    ctx.checkpoint("browse-traditional-mobile").await?;
    driver
        .query_single("[data-theme-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-theme-toggle][aria-checked=false]")
        .await?;
    zipeek_e2e::e2e_ensure!(
        zipeek_e2e::page_objects::browser::no_horizontal_overflow(driver).await?
    );
    ctx.checkpoint("browse-traditional-mobile-light").await?;
    Ok(())
}

pub async fn stored_examples_without_inference(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse/24").await?;
    driver
        .execute(
            include_str!("../../fixtures/browser_probes/dictionary/example_sentences.js"),
            vec![],
        )
        .await?;
    let result: HarnessResult<()> = async {
        ctx.navigate_in_app(AppRoute::new("/browse/26")?).await?;
        driver.query_single("[data-browse-example='3']").await?;
        let examples = driver.find_all_css("[data-browse-example]").await?;
        zipeek_e2e::e2e_ensure_eq!(examples.len(), 3);
        let first = &examples[0];
        zipeek_e2e::e2e_ensure!(first.text().await?.contains("Meaning 1, 2"));
        zipeek_e2e::e2e_ensure!(first.text().await?.contains("zhè ge yàng zi hěn hǎo"));
        zipeek_e2e::e2e_ensure!(
            first
                .query_single("[data-listen]")
                .await?
                .is_displayed()
                .await?
        );
        zipeek_e2e::e2e_ensure_eq!(driver.find_all_css("[data-more-sentences]").await?.len(), 1);
        driver
            .query_single("[data-browse-script]")
            .await?
            .click()
            .await?;
        zipeek_e2e::e2e_ensure_eq!(
            driver
                .query_single("[data-browse-example='1'] p[lang=zh-Hant]")
                .await?
                .text()
                .await?,
            "這個樣子很好。"
        );
        ctx.checkpoint("offline-example-fixture-three-traditional")
            .await?;
        for count in [1, 0] {
            driver
                .execute("exampleProbe.count = arguments[0];", vec![count.into()])
                .await?;
            ctx.navigate_in_app(AppRoute::new("/browse/24")?).await?;
            driver.query_single("[data-browse-examples]").await?;
            ctx.navigate_in_app(AppRoute::new("/browse/26")?).await?;
            let section = driver.query_single("[data-browse-examples]").await?;
            zipeek_e2e::e2e_ensure_eq!(
                section.find_all_css("[data-browse-example]").await?.len(),
                count as usize
            );
            if count == 0 {
                zipeek_e2e::e2e_ensure!(section.text().await?.contains("No stored examples yet."));
            }
        }
        zipeek_e2e::e2e_ensure_eq!(
            FixtureClient::from_ai_url(&ctx.ai_url)?.requests().await?["records"]
                .as_array()
                .ok_or("Missing fixture records")?
                .len(),
            0
        );
        ctx.checkpoint("offline-example-fixture-empty").await?;
        Ok(())
    }
    .await;
    let cleanup = driver.execute("finishExampleProbe();", vec![]).await;
    result?;
    cleanup?;
    Ok(())
}
