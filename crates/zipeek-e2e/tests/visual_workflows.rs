use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn courses_owns_the_available_viewport(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/courses").await?;
    ctx.driver
        .query_single("[data-component='courses-world'][data-state='ready']")
        .await?;
    let fills_viewport = ctx
        .driver
        .execute(
            include_str!("../fixtures/browser_probes/courses_world_viewport.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        fills_viewport,
        "Courses must fill the shell content viewport without padding"
    );
    ctx.checkpoint("courses-world-viewport").await?;
    Ok(())
}

async fn browse_and_practice_layout_contract(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='quick']").await?;
    driver
        .query_single("[data-practice-exercise-stage='choose']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-exercise][aria-pressed='true']")
            .await?
            .is_empty(),
        "Practice setup must not preselect exercises"
    );
    driver
        .query_single("[data-practice-exercise='matching']")
        .await?
        .click()
        .await?;
    driver
        .query_single(
            "[data-practice-exercise='matching'][aria-pressed='true'] [data-exercise-selected]",
        )
        .await?;
    ctx.checkpoint("practice-setup-selection-legibility")
        .await?;
    ctx.open_route("/browse?query=one").await?;
    driver
        .query_single("[data-component='browse-results-list']")
        .await?;
    driver
        .query(By::Css("[data-browse-headword]"))
        .and_displayed()
        .first()
        .await?;
    ctx.checkpoint("browse-compact-headword-layout").await?;
    Ok(())
}

#[tokio::test]
async fn visual_workflows() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let courses = harness
        .run(
            "courses_world_viewport",
            courses_owns_the_available_viewport,
        )
        .await;
    let layout = harness
        .run(
            "browse_and_practice_selection",
            browse_and_practice_layout_contract,
        )
        .await;
    let cleanup = harness.finish().await;
    courses.and(layout).and(cleanup)
}
