use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn obsolete_courses_routes_are_not_found_without_redirects(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    for route in [
        "/courses/vocabulary",
        "/courses/grammar",
        "/courses/characters",
        "/courses/pinyin",
        "/courses/pinyin/tones",
        "/courses/grammar/intro",
        "/courses/grammar/topic/6",
        "/courses/grammar/assessment/grammar-1",
    ] {
        ctx.open_route(route).await?;
        ctx.driver.query_single("[data-route-placeholder]").await?;
        zipeek_e2e::e2e_ensure_eq!(ctx.driver.current_url().await?.fragment(), Some(route));
        zipeek_e2e::e2e_ensure!(ctx.driver.title().await?.starts_with("Page not found"));
    }
    Ok(())
}

#[tokio::test]
async fn superseded_tracks_have_no_aliases_at_both_hosting_bases() -> HarnessResult<()> {
    for base in [SuiteKind::Root, SuiteKind::Pages] {
        let mut harness = Harness::start(base).await?;
        let result = harness
            .run(
                "retired-courses-routes",
                obsolete_courses_routes_are_not_found_without_redirects,
            )
            .await;
        let cleanup = harness.finish().await;
        result.and(cleanup)?;
    }
    Ok(())
}
