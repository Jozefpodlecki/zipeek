use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

async fn match_complete_round(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/icon-pairs").await?;
    driver
        .query_single("[aria-label='Icon Pairs setup']")
        .await?;
    driver
        .query_single("[aria-label='Vocabulary source'] button[aria-pressed='true']")
        .await?;
    driver
        .query_single("[data-component='icon-pairs-shell']")
        .await?;
    driver
        .query_single("[data-icon-pairs-pinyin-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-pinyin-toggle][aria-pressed='true']")
        .await?;
    driver
        .query_single("[data-icon-pairs-audio-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-audio-toggle][aria-pressed='true']")
        .await?;
    driver
        .query_single("[data-icon-pairs-audio-toggle]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-start]:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query_single("[aria-label='Icon Pairs board']")
        .await?;
    driver.query_single("[data-icon-pairs-inspector]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-progress] [data-outcome='Pending']")
            .await?
            .len(),
        6
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-inspected]")
            .await?
            .len(),
        0
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-icon-pairs-tile]").await?.len(),
        12
    );
    zipeek_e2e::e2e_ensure_eq!(driver.find_all_css("[data-icon-choice]").await?.len(), 6);
    zipeek_e2e::e2e_ensure_eq!(driver.find_all_css("[data-hanzi-choice]").await?.len(), 6);
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css("[data-icon-pairs-pinyin]").await?.len(),
        6
    );
    driver
        .query_single("[data-icon-choice='0']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-choice='1']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-choice='1'][aria-pressed='true']")
        .await?;
    driver
        .query_single("[data-icon-pairs-attempts='0']")
        .await?;
    driver
        .query_single("[data-hanzi-choice='0']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-attempts='1'][data-icon-pairs-matched-count='0']")
        .await?;
    for word_index in 0..6 {
        let icon_selector = format!("[data-icon-choice='{word_index}']");
        let hanzi_selector = format!("[data-hanzi-choice='{word_index}']");
        driver.query_single(&icon_selector).await?.click().await?;
        driver.query_single(&hanzi_selector).await?.click().await?;
        driver
            .query_single(&format!("{icon_selector}[data-icon-pairs-matched='true']"))
            .await?;
        driver
            .query_single(&format!("{hanzi_selector}[data-icon-pairs-matched='true']"))
            .await?;
        driver
            .query_single("[data-icon-pairs-inspected] li:first-child")
            .await?;
        driver
            .query_single("[data-icon-pairs-inspector] [aria-label='Play pronunciation']")
            .await?;
    }
    driver
        .query_single("[data-icon-pairs-matched-count='6']")
        .await?;
    driver
        .query_single("[data-hanzi-choice='0']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-attempts='7'][data-icon-pairs-matched-count='6']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-progress] [data-outcome='Matched']")
            .await?
            .len(),
        6
    );
    driver
        .query_single("[aria-label='Run history']")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-inspector] button[data-icon-pairs-history-entry]")
            .await?
            .len(),
        6
    );
    ctx.checkpoint("icon-pairs-complete-round").await?;
    driver
        .query_single("[data-icon-pairs-next]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-icon-pairs-round='2']").await?;
    driver
        .query_single("[data-icon-pairs-attempts='0'][data-icon-pairs-matched-count='0']")
        .await?;
    for word_index in 0..6 {
        driver
            .query_single(format!("[data-icon-choice='{word_index}']"))
            .await?
            .click()
            .await?;
        driver
            .query_single(format!("[data-hanzi-choice='{word_index}']"))
            .await?
            .click()
            .await?;
    }
    driver
        .query_single("[data-icon-pairs-matched-count='6']")
        .await?;
    driver
        .query_single("[aria-label='Run history']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-history-page='1']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-history-entry]")
            .await?
            .len(),
        10
    );
    driver
        .query_single("[aria-label='Next history page']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-history-page='2']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-history-entry]")
            .await?
            .len(),
        2
    );
    driver
        .query_single("[aria-label='Previous history page']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-history-page='1']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-history-entry]")
            .await?
            .len(),
        10
    );
    Ok(())
}

async fn assistance_and_history(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/icon-pairs").await?;
    driver
        .query_single("[data-icon-pairs-start]:not([disabled])")
        .await?
        .click()
        .await?;
    for _ in 0..3 {
        driver
            .query_single("[data-icon-choice='0']")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-hanzi-choice='1']")
            .await?
            .click()
            .await?;
    }
    driver
        .query_single("[data-icon-choice='0'][data-icon-pairs-failed='true']")
        .await?;
    driver
        .query_single("[data-hanzi-choice='0'][data-icon-pairs-failed='true']")
        .await?;
    driver
        .query_single("[data-icon-pairs-progress] [data-outcome='Failed']")
        .await?;
    for _ in 0..2 {
        driver
            .query_single("[data-icon-choice='1']")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-hanzi-choice='2']")
            .await?
            .click()
            .await?;
    }
    driver
        .query_single("[data-icon-choice='1']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-hanzi-choice='1']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-icon-pairs-progress] [data-outcome='Assisted']")
        .await?;
    driver
        .query_single("[aria-label='Run history']")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-history-entry]")
            .await?
            .len(),
        2
    );
    for outcome in ["Failed", "Assisted"] {
        let filter = format!("[data-history-filter='{outcome}']");
        driver.query_single(&filter).await?.click().await?;
        driver
            .query_single(format!("{filter}[aria-pressed='true']"))
            .await?;
        let row = format!("[data-icon-pairs-history-entry][data-history-outcome='{outcome}']");
        driver.query_single(&row).await?;
        zipeek_e2e::e2e_ensure_eq!(
            driver
                .find_all_css("[data-icon-pairs-history-entry]")
                .await?
                .len(),
            1
        );
        driver.query_single(&row).await?.click().await?;
        driver
            .query_single(format!("[data-icon-pairs-reviewed-outcome='{outcome}']"))
            .await?;
        driver
            .query_single("[aria-label='Run history']")
            .await?
            .click()
            .await?;
        driver
            .query_single(format!("{filter}[aria-pressed='true']"))
            .await?;
    }
    driver
        .query_single("[data-history-filter='All']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-history-filter='All'][aria-pressed='true']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-icon-pairs-history-entry]")
            .await?
            .len(),
        2
    );
    Ok(())
}

#[tokio::test]
async fn icon_pairs_assistance_outcomes_and_history() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("icon_pairs_assistance_history", assistance_and_history)
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}

#[tokio::test]
async fn icon_pairs_curated_grid_completes_and_advances() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("icon_pairs_full_round", match_complete_round)
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
