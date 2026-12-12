use page_objects::settings::{self, Section};
use zipeek_e2e::js_scripts::settings as zipeek_e2e_js_scripts_settings;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::{HarnessResult, ScenarioContext, SuiteKind, page_objects};

async fn settings_sections_have_matching_panels(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-settings-tab-button='practice']")
            .await?
            .is_empty(),
        "Matching audio belongs to exercise configuration, not global Settings"
    );
    for section in Section::ALL {
        settings::select_section(driver, section).await?;
        let selected = format!("[data-settings-tab-button='{}']", section.key());
        let button = driver.query_single(&selected).await?;
        zipeek_e2e::e2e_ensure_eq!(button.attr("aria-current").await?.as_deref(), Some("true"));
        zipeek_e2e::e2e_ensure_eq!(
            button.attr("aria-controls").await?.as_deref(),
            Some("settings-active-panel")
        );
        zipeek_e2e::e2e_ensure_eq!(
            driver
                .find_all_css("[data-settings-tab-button][aria-current='true']",)
                .await?
                .len(),
            1,
            "Exactly one Settings section must be current"
        );
        zipeek_e2e::e2e_ensure!(
            driver
                .query_single(settings::ACTIVE_PANEL)
                .await?
                .is_displayed()
                .await?
        );
        let current = driver
            .find_css(settings::PAGE)
            .await?
            .attr("data-settings-tab")
            .await?;
        zipeek_e2e::e2e_ensure_eq!(current.as_deref(), Some(section.key()));
    }
    ctx.checkpoint("settings-all-panels").await?;
    Ok(())
}

async fn font_choices_are_not_inert(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings").await?;
    for key in [
        "system",
        "sans",
        "serif",
        "calligraphy",
        "lxgw-wenkai",
        "ma-shan-zheng",
        "zcool-xiaowei",
        "long-cang",
        "noto-serif-sc",
        "zcool-kuaile",
    ] {
        settings::choose_font(driver, key).await?;
        let actual = driver
            .execute(
                zipeek_e2e_js_scripts_settings::SETTINGS_INTERACTIONS_FONT_CHOICES_ARE_NOT_INERT_01,
                vec![],
            )
            .await?
            .convert::<String>()?;
        zipeek_e2e::e2e_ensure_eq!(actual, key, "Font choice was displayed but not applied");
    }
    for size in ["normal", "large", "extra-large"] {
        settings::choose_character_size(driver, size).await?;
        zipeek_e2e::e2e_ensure_eq!(
            driver
                .execute(
                    zipeek_e2e::js_scripts::settings::SETTINGS_INTERACTIONS_FONT_CHOICES_ARE_NOT_INERT_02,
                    vec![]
                )
                .await?
                .convert::<String>()?,
            size,
            "Selected Character Builder size must be applied to the document"
        );
    }
    settings::choose_character_size(driver, "large").await?;
    driver.refresh().await?;
    settings::select_section(driver, Section::Characters).await?;
    driver
        .query_single("[data-character-size-option='large'][aria-pressed='true']")
        .await?;
    ctx.checkpoint("settings-font-and-size-reload").await?;
    Ok(())
}

async fn browser_service_availability_is_read_only(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    for (section, name) in [(Section::Ai, "ai"), (Section::Images, "image")] {
        ctx.open_route("/settings").await?;
        settings::select_section(driver, section).await?;
        let selector = format!("[data-native-service='{name}']");
        zipeek_e2e::e2e_ensure!(
            driver.find_all_css(&selector).await?.is_empty(),
            "Managed native services belong in desktop Services settings"
        );
    }
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css(
                "[data-settings-tab-button='services'],[data-settings-tab-button='updates']"
            )
            .await?
            .is_empty()
    );
    ctx.checkpoint("browser-service-availability").await?;
    Ok(())
}

fn scenarios() -> Vec<zipeek_e2e::ScenarioCase> {
    vec![
        zipeek_e2e::ScenarioCase::new(
            "settings_sections_have_matching_panels",
            settings_sections_have_matching_panels,
        ),
        zipeek_e2e::ScenarioCase::new(
            "settings_font_choices_apply_and_persist",
            font_choices_are_not_inert,
        ),
        zipeek_e2e::ScenarioCase::new(
            "browser_service_availability_is_read_only",
            browser_service_availability_is_read_only,
        ),
    ]
}

#[tokio::test]
async fn settings_interactions_root() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn settings_interactions_pages() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Pages, scenarios()).await
}
