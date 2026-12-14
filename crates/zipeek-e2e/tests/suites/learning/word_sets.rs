use std::time::Duration;
use tokio::time::Instant;
use zipeek_e2e::page_objects::browser;
use zipeek_e2e::page_objects::{WebDriverActions, selectors};
use zipeek_e2e::page_objects::practice_setup::{ExerciseId, PracticeSetup};
use zipeek_e2e::{HarnessResult, ScenarioContext};

pub async fn personal_sets_persist_across_navigation_and_backup_rejects_invalid_data(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/word-sets").await?;
    ctx.checkpoint("word-sets-initial-state").await?;
    driver
        .query_single("[data-open-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-new-word-set]")
        .await?
        .send_keys("E2E saved vocabulary")
        .await?;
    driver
        .find_css("[data-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single(selectors::word_sets::SELECTABLE_OPTION)
        .await?;
    ctx.checkpoint_visible("word-set-created", "[data-target-word-set]")
        .await?;
    let saved_sets = browser::saved_word_sets(driver).await?;
    zipeek_e2e::e2e_ensure!(saved_sets.iter().any(|set| {
        set["id"]
            .as_str()
            .is_some_and(|id| id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
            && set["name"] == "E2E saved vocabulary"
            && set["word_ids"]
                .as_array()
                .is_some_and(|words| words.is_empty())
    }));

    let stable_id = saved_sets
        .iter()
        .find(|set| set["name"] == "E2E saved vocabulary")
        .and_then(|set| set["id"].as_str())
        .ok_or("New Word Set did not receive a stable ID")?
        .to_owned();

    let setup = PracticeSetup::new(&ctx);
    setup.choose_only(ExerciseId::Matching).await?;
    setup.configure().await?;
    driver.click("[data-practice-continue]").await?;
    let closed = "[data-practice-material-section='collections']:not([open]) > summary";
    if !driver.find_all_css(closed).await?.is_empty() {
        driver.click(closed).await?;
    }
    let search = driver.query_single("#practice-collections").await?;
    search.click().await?;
    search.send_keys(&stable_id).await?;
    let choice = driver.query_single(&format!("[data-material-option='personal:{stable_id}']")).await?;
    zipeek_e2e::e2e_ensure!(!choice.is_enabled().await?, "Empty Word Sets cannot be selected");

    ctx.open_route("/word-sets").await?;
    driver.refresh().await?;
    let reloaded = browser::saved_word_sets(driver).await?;
    zipeek_e2e::e2e_ensure!(
        reloaded.iter().any(|set| set["id"] == stable_id),
        "Word Set identity changed on reload"
    );
    driver
        .query_single(selectors::word_sets::SELECTABLE_OPTION)
        .await?;
    ctx.open_route("/profile").await?;
    driver
        .find_css("[data-tab='backup']")
        .await?
        .click()
        .await?;
    driver
        .find_css("[data-export-word-sets]")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(driver
        .execute(
            zipeek_e2e::js_scripts::learning::WORD_SETS_PERSONAL_SETS_PERSIST_ACROSS_NAVIGATION_AND_BACKUP_REJECTS_INVALID_DATA_01,
            vec![],
        )
        .await?
        .convert::<bool>()?);

    let backup = driver.find_css("[data-word-set-backup-json]").await?;
    backup.clear().await?;
    backup.send_keys("not valid json").await?;
    driver
        .find_css("[data-import-word-sets]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-component='word-set-backup'] [role='alert']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        zipeek_e2e::page_objects::browser::saved_word_sets(driver).await?,
        saved_sets,
        "Importing invalid JSON must preserve the existing saved vocabulary, not just its count"
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_css("[data-database-state='ready']")
            .await?
            .is_displayed()
            .await?,
        "Personal Word Set edits must not invalidate shared dictionary availability"
    );
    ctx.open_route("/browse").await?;
    ctx.checkpoint_visible(
        "word-set-navigation-restored",
        "[data-component='browse-page']",
    )
    .await?;
    ctx.checkpoint("word-sets-verified-result").await?;
    Ok(())
}

pub async fn dictionary_search_is_independent_of_saved_word_sets(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/word-sets").await?;
    driver
        .query_single("[data-open-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-new-word-set]")
        .await?
        .send_keys("Separate collection")
        .await?;
    driver
        .find_css("[data-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single(selectors::word_sets::SELECTABLE_OPTION)
        .await?;
    ctx.open_route("/browse").await?;
    driver
        .query_single("[data-component='browse-search-form']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-browse-word-set]")
            .await?
            .is_empty()
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-target-word-set]")
            .await?
            .is_empty()
    );
    driver.query_single("[data-browse-filter-toggle]").await?;
    Ok(())
}

pub async fn deleting_personal_set_persists_without_touching_dictionary(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/word-sets").await?;
    driver
        .query_single("[data-open-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-new-word-set]")
        .await?
        .send_keys("Removal guard")
        .await?;
    driver
        .find_css("[data-create-word-set]")
        .await?
        .click()
        .await?;
    driver
        .query_single(selectors::word_sets::SELECTABLE_OPTION)
        .await?;
    driver.click(selectors::word_sets::DELETE).await?;
    driver
        .query_single("[role='alertdialog'][aria-modal='true']")
        .await?;
    driver
        .find_css("[data-cancel-action=delete-word-set]")
        .await?
        .click()
        .await?;
    browser::wait_for_confirmation_closed(driver).await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-confirm-action=delete-word-set]")
            .await?
            .is_empty(),
        "Cancelling deletion must close the confirmation dialog"
    );
    driver.click(selectors::word_sets::DELETE).await?;
    driver
        .find_css("[data-confirm-action=delete-word-set]")
        .await?
        .click()
        .await?;
    browser::wait_for_confirmation_closed(driver).await?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !browser::saved_word_sets(driver).await?.is_empty() {
        if Instant::now() >= deadline {
            return Err("Word Set deletion did not finish".into());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    driver.refresh().await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-target-word-set][data-selected-word-set-id]:not([data-selected-word-set-id=''])")
            .await?
            .is_empty()
    );
    zipeek_e2e::e2e_ensure!(
        zipeek_e2e::page_objects::browser::saved_word_sets(driver)
            .await?
            .is_empty()
    );
    ctx.open_route("/browse").await?;
    driver
        .query_single("[data-component='browse-page']")
        .await?;
    ctx.checkpoint_visible(
        "word-set-deletion-persisted",
        "[data-component='browse-page']",
    )
    .await?;
    Ok(())
}
