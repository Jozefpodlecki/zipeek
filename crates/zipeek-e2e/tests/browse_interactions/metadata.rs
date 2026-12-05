use zipeek_e2e::{
    AppRoute, HarnessResult, ScenarioContext,
    page_objects::{WebDriverActions, WebElementQueryActions},
};

pub async fn catalogue_survives_navigation_and_coalesces_pending_initialization(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .execute(
            include_str!("../../fixtures/browser_probes/dictionary/filter_catalogue.js"),
            vec![],
        )
        .await?;
    let result: HarnessResult<()> = async {
        driver
            .execute("catalogueProbe.hold = true;", vec![])
            .await?;
        ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
        driver
            .query_single("[data-filter-catalogue-state=loading]")
            .await?;
        let intercepted = driver
            .execute_async(
                "const done = arguments[arguments.length - 1]; catalogueProbe.observed.then(done);",
                vec![],
            )
            .await?
            .convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(
            intercepted,
            "Catalogue query must be in flight before navigation"
        );
        ctx.navigate_in_app(AppRoute::new("/profile")?).await?;
        ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
        driver
            .query_single("[data-filter-catalogue-state=loading]")
            .await?;
        let requests = driver
            .execute("return catalogueProbe.requests;", vec![])
            .await?
            .convert::<u32>()?;
        zipeek_e2e::e2e_ensure_eq!(requests, 1);
        driver.execute("releaseCatalogue();", vec![]).await?;
        driver
            .query_single("[data-filter-catalogue-state=ready]")
            .await?;
        for _ in 0..3 {
            ctx.navigate_in_app(AppRoute::new("/settings")?).await?;
            ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
            driver
                .query_single("[data-filter-catalogue-state=ready]")
                .await?;
        }
        let requests = driver
            .execute("return catalogueProbe.requests;", vec![])
            .await?
            .convert::<u32>()?;
        zipeek_e2e::e2e_ensure_eq!(requests, 1);
        ctx.checkpoint("catalogue-reused-after-navigation").await?;
        Ok(())
    }
    .await;
    let cleanup = driver.execute("finishCatalogueProbe();", vec![]).await;
    result?;
    cleanup?;
    Ok(())
}

pub async fn catalogue_failure_can_retry_without_poisoning_the_session(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .execute(
            include_str!("../../fixtures/browser_probes/dictionary/filter_catalogue.js"),
            vec![],
        )
        .await?;
    let result: HarnessResult<()> = async {
        driver
            .execute("catalogueProbe.failNext = true;", vec![])
            .await?;
        ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
        driver
            .query_single("[data-filter-catalogue-state=failed]")
            .await?;
        driver
            .query_single("[data-browse-filter-toggle]")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-filter-catalogue-retry]")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-filter-catalogue-state=ready]")
            .await?;
        ctx.navigate_in_app(AppRoute::new("/profile")?).await?;
        ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
        driver
            .query_single("[data-filter-catalogue-state=ready]")
            .await?;
        let requests = driver
            .execute("return catalogueProbe.requests;", vec![])
            .await?
            .convert::<u32>()?;
        zipeek_e2e::e2e_ensure_eq!(requests, 2);
        ctx.checkpoint("catalogue-retry-recovered").await?;
        Ok(())
    }
    .await;
    let cleanup = driver.execute("finishCatalogueProbe();", vec![]).await;
    result?;
    cleanup?;
    Ok(())
}

pub async fn detail_grammar_and_sense_relationship_navigation(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse/24").await?;
    let grammar = driver
        .query_single("[data-dictionary-sense] [data-dictionary-grammar] a")
        .await?;
    zipeek_e2e::e2e_ensure!(
        grammar
            .attr("href")
            .await?
            .is_some_and(|href| href.contains("/courses/grammar/"))
    );
    grammar.click().await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single("[data-component=main-content]")
            .await?
            .text()
            .await?
            .contains("not yet authored")
    );
    ctx.open_route("/browse/65").await?;
    let sense = driver.query_single("[data-dictionary-sense]").await?;
    let outgoing = sense
        .query_single("[data-relation-direction=outgoing]")
        .await?;
    zipeek_e2e::e2e_ensure!(outgoing.text().await?.contains("Related term"));
    zipeek_e2e::e2e_ensure!(outgoing.text().await?.contains("sense 1"));
    outgoing
        .query_single("a[href='#/browse/64']")
        .await?
        .click()
        .await?;
    driver
        .query_single(
            "[data-dictionary-sense] [data-relation-direction=incoming] a[href='#/browse/65']",
        )
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-dictionary-sense] [data-relation-direction=outgoing]")
        .await?;
    ctx.checkpoint("detail-grammar-and-directed-sense-relations")
        .await?;
    Ok(())
}
