use serde_json::Value;
use thirtyfour::prelude::Key;
use zipeek_e2e::{
    ChromeDevTools, Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    page_objects::WebDriverActions,
};

const TRIGGER: &str = "[data-learning-dragon] button[aria-controls='dragon-progress-status']";
const PANEL: &str = "#dragon-progress-status";

async fn geometry(ctx: &ScenarioContext, width: u32) -> HarnessResult<()> {
    let result = ctx.driver.execute_async(r#"
        const done = arguments[arguments.length - 1];
        const header = document.querySelector('[data-component="app-header"]');
        const trigger = document.querySelector('[data-learning-dragon] button');
        const art = trigger?.querySelector('svg[data-header-dragon-art]');
        const raster = art?.querySelector('image');
        if (!header || !trigger || !art || !raster) return done({error:'Missing dragon header'});
        const source = raster.getAttribute('href');
        const image = new Image();
        image.onload = () => {
            const h = header.getBoundingClientRect(), t = trigger.getBoundingClientRect();
            const brand = header.querySelector('[data-brand-link]').getBoundingClientRect();
            const theme = header.querySelector('[data-theme-toggle]').getBoundingClientRect();
            const menu = header.querySelector('[data-drawer-toggle]').getBoundingClientRect();
            const matrix = raster.getScreenCTM();
            const head = new DOMPoint(180,350).matrixTransform(matrix);
            const r = art.getBoundingClientRect(), view = art.viewBox.baseVal;
            done({
                source, imageWidth:image.naturalWidth, imageHeight:image.naturalHeight,
                headerHeight:h.height, triggerWidth:t.width, artWidth:r.width,
                isotropic: Math.abs(matrix.a-matrix.d)<0.000001 && Math.abs(matrix.b)<0.000001 && Math.abs(matrix.c)<0.000001,
                naturalRatio: Math.abs(r.width/r.height-view.width/view.height)<0.001,
                separate: brand.right<=t.left && t.right<=theme.left && menu.right<=brand.left,
                headVisible: head.x>=t.left && head.x<=t.right && head.y>=t.top && head.y<=t.bottom,
                inViewport: t.left>=0 && theme.right<=innerWidth && menu.left>=0,
                noOverflow: document.documentElement.scrollWidth<=innerWidth,
                theme: document.documentElement.getAttribute('data-theme')
            });
        };
        image.onerror = () => done({error:'Dragon asset did not load',source});
        image.src = source;
    "#, vec![]).await?.convert::<Value>()?;
    e2e_ensure!(
        result.get("error").is_none(),
        "Dragon rendering failed: {result}"
    );
    for property in [
        "isotropic",
        "naturalRatio",
        "separate",
        "headVisible",
        "inViewport",
        "noOverflow",
    ] {
        e2e_ensure_eq!(
            result[property].as_bool(),
            Some(true),
            "Header invariant {property} failed at {width}px: {result}"
        );
    }
    e2e_ensure_eq!(result["imageWidth"].as_u64(), Some(2172));
    e2e_ensure_eq!(result["imageHeight"].as_u64(), Some(724));
    e2e_ensure_eq!(result["headerHeight"].as_f64(), Some(48.0));
    let expected = if ctx.base_url.contains("/zipeek") {
        "/zipeek/practice/header-dragon-wide.png"
    } else {
        "/practice/header-dragon-wide.png"
    };
    e2e_ensure_eq!(result["source"].as_str(), Some(expected));
    if width >= 1280 {
        e2e_ensure!(
            result["artWidth"]
                .as_f64()
                .is_some_and(|value| value > 350.0),
            "Desktop dragon must remain a long illustration: {result}"
        );
    }
    if width <= 390 {
        e2e_ensure!(
            result["triggerWidth"]
                .as_f64()
                .is_some_and(|value| value >= 80.0),
            "Mobile head needs recognizable space: {result}"
        );
    }
    Ok(())
}

async fn responsive_artwork(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=learning").await?;
    let consent = ctx.driver.query_single("[data-personal-learning-history-toggle]").await?;
    if !consent.is_selected().await? { consent.click().await?; }
    ctx.driver.query_single("[data-learning-dragon]").await?;
    let driver = &ctx.driver;
    for width in [1920, 1280, 768, 390, 320] {
        ctx.viewport()
            .viewport(width, if width <= 390 { 844 } else { 1000 }, width <= 390)
            .await?;
        for theme in 0..2 {
            geometry(&ctx, width).await?;
            ctx.checkpoint(&format!("header-dragon-{width}-theme-{theme}"))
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
    let consent = ctx.driver.query_single("[data-personal-learning-history-toggle]").await?;
    if !consent.is_selected().await? { consent.click().await?; }
    ctx.driver.query_single("[data-learning-dragon]").await?;
    let trigger = driver.query_single(TRIGGER).await?;
    e2e_ensure_eq!(
        trigger.attr("aria-label").await?.as_deref(),
        Some("Dragon learning progress status")
    );
    trigger.click().await?;
    driver
        .query_single(&format!("{TRIGGER}[aria-expanded='true']"))
        .await?;
    let panel = driver
        .query_single(&format!("{PANEL}[aria-hidden='false']"))
        .await?;
    e2e_ensure!(panel.text().await?.contains("Dragon progress unavailable"));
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
    ctx.checkpoint_visible("header-dragon-keyboard-details", PANEL)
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
    let fits = driver.execute("const r=document.querySelector(arguments[0]).getBoundingClientRect();return r.left>=0 && r.right<=innerWidth;",vec![PANEL.into()]).await?.convert::<bool>()?;
    e2e_ensure!(fits, "Mobile details must stay within the viewport");
    geometry(&ctx, 320).await?;
    ctx.checkpoint_visible("header-dragon-mobile-details", PANEL)
        .await
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run("header-dragon-artwork-responsive", responsive_artwork)
        .await?;
    harness
        .run(
            "header-dragon-details-keyboard",
            details_keyboard_and_reduced_motion,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn header_dragon_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn header_dragon_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
