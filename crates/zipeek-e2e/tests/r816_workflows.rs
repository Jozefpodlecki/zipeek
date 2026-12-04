use zipeek_e2e::{
    HarnessResult, ScenarioCase, ScenarioContext, SuiteKind,
    page_objects::{self, WebDriverActions, WebElementQueryActions},
};

async fn catalogue_survives_navigation_and_coalesces_pending_initialization(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/r816/catalogue.js"),
            vec![],
        )
        .await?;
    driver
        .execute("catalogueProbe.hold = true;", vec![])
        .await?;
    ctx.open_route("/browse").await?;
    driver
        .query_single("[data-filter-catalogue-state=loading]")
        .await?;
    ctx.open_route("/profile").await?;
    ctx.open_route("/browse").await?;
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
        ctx.open_route("/settings").await?;
        ctx.open_route("/browse").await?;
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

async fn catalogue_failure_can_retry_without_poisoning_the_session(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .execute(
            include_str!("../fixtures/browser_probes/r816/catalogue.js"),
            vec![],
        )
        .await?;
    driver
        .execute("catalogueProbe.failNext = true;", vec![])
        .await?;
    ctx.open_route("/browse").await?;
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
    ctx.open_route("/profile").await?;
    ctx.open_route("/browse").await?;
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

async fn rapid_drawer_navigation_queues_personal_storage_operations(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    page_objects::word_sets::create(driver, "R816 navigation").await?;
    ctx.open_route("/settings?section=learning").await?;
    driver
        .query_single("[data-personal-learning-history-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-learning-recording-status]", "Learning is enabled")
        .await?;
    let held = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/r816/navigation_contention.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(held);
    let routes = driver.execute_async("const done = arguments[arguments.length - 1]; rapidDrawerNavigation().then(done, error => done(String(error)));", vec![]).await?.convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(routes, 30);
    driver
        .execute("releaseHistoryContention();", vec![])
        .await?;
    ctx.open_route("/profile").await?;
    driver
        .query_with_text(
            "[data-word-set-option][data-selected=true]",
            "R816 navigation",
        )
        .await?;
    let checked = driver.execute("return navigationContention.requests.length > 0 && navigationContention.requests.every(request => request.mode === 'exclusive' && !request.ifAvailable) && navigationContention.failures.length === 0;", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        checked,
        "Navigation must queue history operations without showing storage-busy failures"
    );
    driver.refresh().await?;
    driver
        .query_with_text(
            "[data-word-set-option][data-selected=true]",
            "R816 navigation",
        )
        .await?;
    ctx.checkpoint("word-sets-survive-contention-navigation-and-reload")
        .await?;
    Ok(())
}

async fn detail_grammar_and_sense_relationship_navigation(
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

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new(
            "detail_grammar_and_sense_relationships",
            detail_grammar_and_sense_relationship_navigation,
        ),
        ScenarioCase::new(
            "catalogue_session_and_pending_coalescing",
            catalogue_survives_navigation_and_coalesces_pending_initialization,
        ),
        ScenarioCase::new(
            "catalogue_failure_retry",
            catalogue_failure_can_retry_without_poisoning_the_session,
        ),
        ScenarioCase::new(
            "word_sets_rapid_drawer_contention",
            rapid_drawer_navigation_queues_personal_storage_operations,
        ),
    ]
}

#[tokio::test]
async fn r816_workflows_root() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn r816_workflows_pages() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Pages, scenarios()).await
}
