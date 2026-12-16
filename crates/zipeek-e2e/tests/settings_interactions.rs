use page_objects::settings::{self, Section};
use zipeek_e2e::js_scripts::settings as zipeek_e2e_js_scripts_settings;
use zipeek_e2e::page_objects::{WebDriverActions, WebElementQueryActions, browse, navigation};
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
    for section in Section::BROWSER {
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
                "[data-settings-tab-button='database'],[data-settings-tab-button='services'],[data-settings-tab-button='updates']"
            )
            .await?
            .is_empty()
    );
    ctx.checkpoint("browser-service-availability").await?;
    Ok(())
}

async fn responsive_settings_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    for (width, height) in [(320, 568), (390, 850), (768, 1024)] {
        let observed = ctx.viewport().responsive(width, height, width < 600).await?;
        ctx.open_route("/settings").await?;
        settings::wait_for_navigation(driver, Section::Appearance, "compact overview", |state| {
            state.compact_overview()
        }).await?;
        for section in Section::BROWSER {
            settings::select_section(driver, section).await?;
            settings::wait_for_navigation(driver, section, "compact detail", |state| {
                state.section_open(section) && !state.navigation_visible && state.back_visible
            }).await?;
            zipeek_e2e::e2e_ensure!(
                !navigation::has_horizontal_overflow(driver).await?,
                "Settings {} overflows at {}px",
                section.key(), observed.width
            );
            if section == Section::Appearance {
                let grid = driver.execute(zipeek_e2e_js_scripts_settings::THEME_GRID_STATE, vec![]).await?;
                let grid = grid.json();
                zipeek_e2e::e2e_ensure!(grid["count"] == 6 && grid["contained"] == true,
                    "Theme cards must fit the Settings panel: {grid}");
            }
        }
        driver.click(settings::BACK).await?;
        settings::wait_for_navigation(driver, Section::Appearance, "return to categories", |state| {
            state.compact_overview()
        }).await?;
        settings::select_section(driver, Section::Characters).await?;
        driver.back().await?;
        settings::wait_for_navigation(driver, Section::Characters, "history back", |state| {
            state.compact_overview()
        }).await?;
    }
    ctx.open_route("/settings?section=appearance").await?;
    settings::wait_for_navigation(driver, Section::Appearance, "compact deep link", |state| {
        state.section_open(Section::Appearance) && state.back_visible && !state.navigation_visible
    }).await?;
    ctx.viewport().responsive(1440, 900, false).await?;
    settings::wait_for_navigation(driver, Section::Appearance, "wide split view", |state| {
        state.section_open(Section::Appearance) && state.navigation_visible && !state.back_visible
    }).await?;
    ctx.viewport().responsive(390, 850, true).await?;
    settings::wait_for_navigation(driver, Section::Appearance, "resized detail", |state| {
        state.section_open(Section::Appearance) && !state.navigation_visible && state.back_visible
    }).await?;
    ctx.checkpoint("settings-responsive-navigation").await?;
    Ok(())
}

async fn lexical_presentation_applies_to_browse_and_persists(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings?section=presentation").await?;
    settings::select_section(driver, Section::Presentation).await?;
    driver.click("[data-presentation-reset]").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-field='meaning']").await?;
    driver.query_single("[data-presentation-required='primary_form']").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-layout='vertical']").await?;
    driver.click("[data-presentation-layout-control] button[aria-label='Horizontal']").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-layout='horizontal']").await?;
    driver.click("[data-presentation-visibility='meaning']").await?;
    driver.query_single("[data-presentation-visibility='meaning'][aria-checked='false']").await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-presentation-preview] [data-presentation-field='meaning']").await?.is_empty());
    driver.click("[data-presentation-earlier='entry_type']").await?;
    driver.click("[data-presentation-earlier='entry_type']").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-field='entry_type'] + [data-presentation-field='pronunciation']").await?;
    driver.refresh().await?;
    settings::select_section(driver, Section::Presentation).await?;
    driver.query_single("[data-presentation-visibility='meaning'][aria-checked='false']").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-field='entry_type'] + [data-presentation-field='pronunciation']").await?;
    driver.query_single("[data-presentation-preview] [data-presentation-layout='horizontal']").await?;
    ctx.checkpoint("presentation-customized-preview").await?;

    ctx.open_route("/browse?query=%E5%94%B1K").await?;
    let card = browse::word_card(driver, "唱K").await?;
    zipeek_e2e::e2e_ensure!(card.find_all_css("[data-presentation-field='meaning']").await?.is_empty());
    card.query_single("[data-presentation-field='entry_type'] + [data-presentation-field='pronunciation']").await?;
    card.query_single("[data-presentation-layout='horizontal']").await?;
    card.query_single(browse::LISTEN).await?;
    card.query_single(browse::ENTRY_LINK).await?;

    ctx.open_route("/settings?section=presentation").await?;
    settings::select_section(driver, Section::Presentation).await?;
    driver.click("[data-presentation-reset]").await?;
    driver.query_single("[data-presentation-visibility='meaning'][aria-checked='true']").await?;
    ctx.open_route("/browse?query=%E5%94%B1K").await?;
    let card = browse::word_card(driver, "唱K").await?;
    card.query_single("[data-presentation-layout='vertical']").await?;
    let meaning = card.query_single("[data-presentation-field='meaning']").await?;
    zipeek_e2e::e2e_ensure!(meaning.text().await?.contains("to sing karaoke"));
    card.query_single("[data-presentation-field='pronunciation'] + [data-presentation-field='meaning']").await?;
    ctx.checkpoint("presentation-default-browse").await?;
    Ok(())
}

fn scenarios() -> Vec<zipeek_e2e::ScenarioCase> {
    vec![
        zipeek_e2e::ScenarioCase::new(
            "settings_sections_have_matching_panels",
            settings_sections_have_matching_panels,
        ),
        zipeek_e2e::ScenarioCase::new(
            "settings_responsive_navigation",
            responsive_settings_navigation,
        ),
        zipeek_e2e::ScenarioCase::new(
            "lexical_presentation_applies_to_browse_and_persists",
            lexical_presentation_applies_to_browse_and_persists,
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
