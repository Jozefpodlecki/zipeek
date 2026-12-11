use serde::Deserialize;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq};

async fn rapid_exclusions_preserve_both_edits(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    driver.click("#profile-section-learning").await?;
    driver.click("#profile-tab-excluded-words").await?;
    driver
        .query_single("#profile-exclude-search")
        .await?
        .send_keys("ni")
        .await?;
    driver
        .query_single("#profile-exclude-options > li:first-child button:not([disabled])")
        .await?;
    let preserved = driver.execute(r#"
        const choices = [...document.querySelectorAll('#profile-exclude-options button:not([disabled])')];
        if (choices.length < 2) return false;
        const before = JSON.parse(localStorage.getItem('zipeek.excluded_words') || '[]');
        choices[0].click();
        choices[1].click();
        const after = JSON.parse(localStorage.getItem('zipeek.excluded_words') || '[]');
        return after.length === before.length + 2 && new Set(after).size === after.length;
    "#, vec![]).await?.convert::<bool>()?;
    e2e_ensure!(
        preserved,
        "Two synchronous exclusion actions must preserve both saved memberships"
    );
    ctx.checkpoint("rapid-exclusions-persisted").await
}

async fn sentence_set_creation_is_admitted_once(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    driver.click("#profile-tab-sentence-sets").await?;
    driver
        .query_single("#sentence-set-name:not([disabled])")
        .await?
        .send_keys("Admission fixture")
        .await?;
    driver
        .query_single("[data-sentence-bank-create]:not([disabled])")
        .await?;
    driver.execute("const button = document.querySelector('[data-sentence-bank-create]'); button.click(); button.click();", vec![]).await?;
    driver
        .query_single("[data-sentence-bank-set-name='Admission fixture'][aria-current='true']")
        .await?;
    e2e_ensure_eq!(
        driver
            .find_all_css("[data-sentence-bank-set-name='Admission fixture']")
            .await?
            .len(),
        1
    );
    ctx.checkpoint("sentence-set-single-admission").await
}

#[derive(Deserialize)]
struct GhostCleanup {
    spawned: usize,
    delayed: usize,
    remaining: i32,
}

async fn cloud_celebrations_are_removed_with_their_owner(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/cloud-match").await?;
    driver
        .click("[data-cloud-match-setup] [data-cloud-match-start]:not([disabled])")
        .await?;
    driver
        .query_single("[data-cloud-motion-controller]")
        .await?;
    let cleanup = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/games/cloud_exit_cleanup.js"),
            vec![],
        )
        .await?
        .convert::<GhostCleanup>()?;
    e2e_ensure_eq!(
        cleanup.spawned,
        2,
        "The match must create its two exit ghosts before navigation"
    );
    e2e_ensure_eq!(
        cleanup.delayed,
        2,
        "Both natural expiry timers must be delayed"
    );
    e2e_ensure_eq!(
        cleanup.remaining,
        0,
        "Unmount must remove ghosts even while their delayed timer has not fired"
    );
    ctx.checkpoint("cloud-exit-owner-cleanup").await
}

#[tokio::test]
async fn architectural_lifecycle_regressions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "rapid-exclusion-membership",
            rapid_exclusions_preserve_both_edits,
        )
        .await?;
    harness
        .run(
            "sentence-set-single-admission",
            sentence_set_creation_is_admitted_once,
        )
        .await?;
    harness
        .run(
            "cloud-exit-owner-cleanup",
            cloud_celebrations_are_removed_with_their_owner,
        )
        .await?;
    harness.finish().await
}
