use serde_json::Value;
use thirtyfour::prelude::Key;
use zipeek_e2e::{
    ChromeDevTools, Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    page_objects::WebDriverActions,
};

const TRIGGER: &str = "[data-learning-progress] button[aria-controls='learning-progress-status']";
const PANEL: &str = "#learning-progress-status";

async fn geometry(ctx: &ScenarioContext, width: u32) -> HarnessResult<()> {
    let result = ctx
        .driver
        .execute_async(
            include_str!("../fixtures/browser_probes/header_progress/geometry.js"),
            vec![],
        )
        .await?
        .convert::<Value>()?;
    e2e_ensure!(
        result.get("error").is_none(),
        "Cloud ribbon rendering failed: {result}"
    );
    for property in [
        "isotropic",
        "separate",
        "inViewport",
        "noOverflow",
        "artInsideTrigger",
    ] {
        e2e_ensure_eq!(
            result[property].as_bool(),
            Some(true),
            "Header invariant {property} failed at {width}px: {result}"
        );
    }
    e2e_ensure_eq!(result["headerHeight"].as_f64(), Some(48.0));
    e2e_ensure!(
        result["artWidth"]
            .as_f64()
            .is_some_and(|value| value <= 900.0),
        "Cloud ribbon must respect its maximum width: {result}"
    );
    if width >= 1280 {
        e2e_ensure!(
            result["artWidth"]
                .as_f64()
                .is_some_and(|value| value > 350.0),
            "Desktop ribbon must use available central space: {result}"
        );
    }
    Ok(())
}

async fn responsive_artwork(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=learning").await?;
    let consent = ctx
        .driver
        .query_single("[data-personal-learning-history-toggle]")
        .await?;
    if !consent.is_selected().await? {
        consent.click().await?;
    }
    ctx.driver
        .query_single("[data-learning-progress][data-progress-state=unscored]")
        .await?;
    let driver = &ctx.driver;
    e2e_ensure!(
        driver
            .find_all_css("[data-component=desktop-window-controls], [data-tauri-drag-region]")
            .await?
            .is_empty(),
        "Browser header must not expose native window controls or drag regions"
    );
    for width in [1920, 1280, 768, 390, 320] {
        ctx.viewport()
            .viewport(width, if width <= 390 { 844 } else { 1000 }, width <= 390)
            .await?;
        for theme in 0..2 {
            geometry(&ctx, width).await?;
            ctx.checkpoint(&format!("header-progress-{width}-theme-{theme}"))
                .await?;
            let toggle = driver.query_single("[data-theme-toggle]").await?;
            let dark = toggle.attr("aria-checked").await?.as_deref() == Some("true");
            toggle.click().await?;
            driver
                .query_single(&format!("[data-theme-toggle][aria-checked='{}']", !dark))
                .await?;
        }
    }
    Ok(())
}

async fn details_keyboard_and_reduced_motion(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ChromeDevTools::new(driver).reduced_motion(true).await?;
    ctx.open_route("/settings?section=learning").await?;
    let consent = ctx
        .driver
        .query_single("[data-personal-learning-history-toggle]")
        .await?;
    if !consent.is_selected().await? {
        consent.click().await?;
    }
    ctx.driver
        .query_single("[data-learning-progress][data-progress-state=unscored]")
        .await?;
    let trigger = driver.query_single(TRIGGER).await?;
    e2e_ensure_eq!(
        trigger.attr("aria-label").await?.as_deref(),
        Some("Learning progress status")
    );
    trigger.click().await?;
    driver
        .query_single(&format!("{TRIGGER}[aria-expanded='true']"))
        .await?;
    let panel = driver
        .query_single(&format!("{PANEL}[aria-hidden='false']"))
        .await?;
    e2e_ensure!(panel.text().await?.contains("No overall progress score"));
    e2e_ensure!(
        !panel.text().await?.contains('%'),
        "Unverified evidence must not invent mastery percentages"
    );
    e2e_ensure_eq!(panel.css_value("transition-property").await?, "none");
    trigger.send_keys(Key::Escape).await?;
    driver
        .query_single(&format!("{TRIGGER}[aria-expanded='false']"))
        .await?;
    e2e_ensure_eq!(driver.active_element().await?, trigger.clone());
    trigger.send_keys(Key::Enter).await?;
    driver
        .query_single(&format!("{TRIGGER}[aria-expanded='true']"))
        .await?;
    ctx.checkpoint_visible("header-progress-keyboard-details", PANEL)
        .await?;
    driver.click("[data-theme-toggle]").await?;
    driver
        .query_single(&format!("{TRIGGER}[aria-expanded='false']"))
        .await?;
    ctx.viewport().viewport(320, 844, true).await?;
    driver.click(TRIGGER).await?;
    driver
        .query_single(&format!("{PANEL}[aria-hidden='false']"))
        .await?;
    let fits = driver
        .execute(
            include_str!("../fixtures/browser_probes/header_progress/panel_fits.js"),
            vec![PANEL.into()],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(fits, "Mobile details must stay within the viewport");
    geometry(&ctx, 320).await?;
    ctx.checkpoint_visible("header-progress-mobile-details", PANEL)
        .await
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run("header-progress-artwork-responsive", responsive_artwork)
        .await?;
    harness
        .run(
            "header-progress-details-keyboard",
            details_keyboard_and_reduced_motion,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn header_progress_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn header_progress_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
