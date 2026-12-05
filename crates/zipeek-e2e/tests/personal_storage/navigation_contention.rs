use serde::Deserialize;
use serde_json::json;
use zipeek_e2e::{
    HarnessResult, ScenarioContext,
    page_objects::{self, WebDriverActions},
};

const NAVIGATION_CYCLES: usize = 5;
const ROUTES: [&str; 6] = [
    "/browse",
    "/stats",
    "/courses",
    "/profile",
    "/settings",
    "/practice",
];
const WORD_SET_NAME: &str = "Navigation contention";

#[derive(Deserialize)]
struct NavigationResult {
    routes: Vec<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct LockRequest {
    mode: String,
    if_available: bool,
}

#[derive(Deserialize)]
struct ContentionResult {
    requests: Vec<LockRequest>,
    failures: Vec<String>,
}

pub async fn rapid_drawer_navigation_queues_personal_storage_operations(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    page_objects::word_sets::create(driver, WORD_SET_NAME).await?;
    ctx.open_route("/settings?section=learning").await?;
    driver
        .query_single("[data-personal-learning-history-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_with_text("[data-learning-recording-status]", "Learning is enabled")
        .await?;
    let navigation = driver
        .execute_async(
            include_str!("../../fixtures/browser_probes/personal_storage/navigation_contention.js"),
            vec![json!(ROUTES), json!(NAVIGATION_CYCLES)],
        )
        .await?
        .convert::<NavigationResult>()?;
    zipeek_e2e::e2e_ensure!(
        navigation.error.is_none(),
        "Rapid drawer navigation failed: {:?}",
        navigation.error
    );
    let expected: Vec<_> = ROUTES
        .repeat(NAVIGATION_CYCLES)
        .into_iter()
        .map(str::to_owned)
        .collect();
    zipeek_e2e::e2e_ensure_eq!(navigation.routes, expected);
    ctx.open_route("/profile").await?;
    driver
        .query_with_text("[data-word-set-option][data-selected=true]", WORD_SET_NAME)
        .await?;
    let result = driver
        .execute("return finishNavigationContention();", vec![])
        .await?
        .convert::<ContentionResult>()?;
    zipeek_e2e::e2e_ensure!(
        !result.requests.is_empty(),
        "No personal-history lock requests were observed during navigation"
    );
    for (index, request) in result.requests.iter().enumerate() {
        zipeek_e2e::e2e_ensure!(
            !request.if_available,
            "History lock request {index} used fail-fast acquisition"
        );
        zipeek_e2e::e2e_ensure!(
            request.mode == "exclusive",
            "History lock request {index} used unexpected mode {:?}",
            request.mode
        );
    }
    zipeek_e2e::e2e_ensure!(
        result.failures.is_empty(),
        "Navigation displayed storage failures: {:?}",
        result.failures
    );
    driver.refresh().await?;
    driver
        .query_with_text("[data-word-set-option][data-selected=true]", WORD_SET_NAME)
        .await?;
    ctx.checkpoint("word-sets-survive-contention-navigation-and-reload")
        .await?;
    Ok(())
}
