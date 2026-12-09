use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn courses_owns_one_route_inside_the_existing_shell(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/courses").await?;
    driver
        .query_single("[data-component='courses-world']")
        .await?;
    driver.query_single("[data-component='app-shell']").await?;
    zipeek_e2e::e2e_ensure!(driver.current_url().await?.fragment() == Some("/courses"));
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-course-tracks], [data-mosaic-region], [data-pinyin-region], [data-vocabulary-region]").await?.is_empty());
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-navigation-link][href='#/courses']")
            .await?
            .len(),
        1
    );
    driver.refresh().await?;
    driver
        .query_single("[data-component='courses-world']")
        .await?;
    zipeek_e2e::e2e_ensure!(driver.current_url().await?.fragment() == Some("/courses"));
    Ok(())
}

#[tokio::test]
async fn courses_world_entry_at_both_hosting_bases() -> HarnessResult<()> {
    for base in [SuiteKind::Root, SuiteKind::Pages] {
        let mut harness = Harness::start(base).await?;
        let result = harness
            .run(
                "courses-world-entry",
                courses_owns_one_route_inside_the_existing_shell,
            )
            .await;
        let cleanup = harness.finish().await;
        result.and(cleanup)?;
    }
    Ok(())
}
