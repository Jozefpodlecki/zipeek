use thirtyfour::prelude::Key;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::page_objects::browser::remove_local_storage;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq};

const DOWNLOAD: &str = "[data-landing-download]";
const OFFICIAL_PAGES: &str = "https://jozefpodlecki.dev/zipeek/";
const RELEASES: &str = "https://github.com/Jozefpodlecki/zipeek/releases";

async fn open_landing(ctx: &ScenarioContext, url: &str) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver.goto(url).await?;
    remove_local_storage(driver, "zipeek.preferences.v1").await?;
    driver.refresh().await?;
    e2e_ensure!(
        driver.query_single("[data-component='welcome-landing']").await?.is_displayed().await?,
        "Landing must be visible at {url}"
    );
    Ok(())
}

async fn assert_local_download_absent(ctx: ScenarioContext, pathname: &str) -> HarnessResult<()> {
    let url = format!("{}/", ctx.base_url.trim_end_matches('/'));
    open_landing(&ctx, &url).await?;
    let actual = ctx.driver.current_url().await?;
    e2e_ensure!(
        matches!(actual.host_str(), Some("127.0.0.1" | "localhost")),
        "Expected a local origin, got {actual}"
    );
    e2e_ensure_eq!(
        actual.path(),
        pathname,
        "Unexpected local deployment path at {actual}"
    );
    e2e_ensure_eq!(
        ctx.driver.find_all_css(DOWNLOAD).await?.len(),
        0,
        "Download must be absent from the DOM at {actual}"
    );
    ctx.checkpoint_visible("onboarding-download-absent", "[data-component='welcome-landing']")
        .await?;
    Ok(())
}

async fn assert_download_link(ctx: &ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let url = driver.current_url().await?;
    let links = driver.find_all_css(DOWNLOAD).await?;
    e2e_ensure_eq!(
        links.len(),
        1,
        "Expected exactly one download link at {url}"
    );
    let link = &links[0];
    e2e_ensure!(
        link.is_displayed().await?,
        "Download link must be visible at {url}"
    );
    e2e_ensure_eq!(link.tag_name().await?, "a");
    e2e_ensure_eq!(link.text().await?, "Download Zipeek");
    e2e_ensure_eq!(link.attr("href").await?.as_deref(), Some(RELEASES));
    e2e_ensure_eq!(link.attr("target").await?.as_deref(), Some("_blank"));
    let rel = link.attr("rel").await?.unwrap_or_default();
    e2e_ensure!(rel.split_whitespace().any(|value| value == "noopener"));
    e2e_ensure!(rel.split_whitespace().any(|value| value == "noreferrer"));
    Ok(())
}

async fn official_pages_download_visible(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver
        .goto(format!("{OFFICIAL_PAGES}__e2e/official-origin.html"))
        .await?;
    driver.query_single("[data-e2e-official-origin]").await?;
    e2e_ensure!(
        driver
            .execute("return window.isSecureContext;", vec![])
            .await?
            .convert::<bool>()?,
        "Official origin fixture must be a secure context"
    );
    open_landing(&ctx, &format!("{OFFICIAL_PAGES}?source=e2e#/")).await?;
    let actual = driver.current_url().await?;
    e2e_ensure_eq!(actual.scheme(), "https");
    e2e_ensure_eq!(actual.host_str(), Some("jozefpodlecki.dev"));
    e2e_ensure_eq!(actual.port_or_known_default(), Some(443));
    e2e_ensure_eq!(actual.path(), "/zipeek/");
    assert_download_link(&ctx).await?;
    let enter = driver.query_single("[data-welcome-enter]:enabled").await?;
    enter.send_keys(Key::Tab).await?;
    e2e_ensure!(
        driver.execute("return document.activeElement.matches('[data-landing-download]');", vec![]).await?.convert::<bool>()?,
        "Download must be keyboard reachable after the journey action"
    );
    ctx.checkpoint_visible("landing-pages-download-visible", DOWNLOAD).await?;
    enter.click().await?;
    driver.query_single("[data-onboarding-form]").await?;
    e2e_ensure!(driver.find_all_css(DOWNLOAD).await?.is_empty(), "Download must be absent during onboarding");
    driver.query_single("[data-onboarding-finish]:enabled").await?.click().await?;
    driver.query_single("[data-home]").await?;
    e2e_ensure!(
        driver.find_all_css(DOWNLOAD).await?.is_empty(),
        "Download belongs only to landing"
    );
    Ok(())
}

#[tokio::test]
async fn onboarding_download_hidden_on_local_deployments() -> HarnessResult<()> {
    let mut root = Harness::start(SuiteKind::Root).await?;
    root.run("onboarding-download-hidden-root", |ctx| {
        assert_local_download_absent(ctx, "/")
    })
    .await?;
    root.finish().await?;
    let mut pages = Harness::start(SuiteKind::Pages).await?;
    pages.run("onboarding-download-hidden-pages", |ctx| {
        assert_local_download_absent(ctx, "/zipeek/")
    })
    .await?;
    pages.finish().await
}

#[tokio::test]
#[ignore = "requires Chrome and OpenSSL for an isolated official HTTPS origin"]
async fn onboarding_download_link_visible_on_official_pages() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::OfficialPages).await?;
    harness
        .run(
            "onboarding-download-visible-official-pages",
            official_pages_download_visible,
        )
        .await?;
    harness.finish().await
}
