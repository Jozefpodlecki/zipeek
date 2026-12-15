use serde_json::json;
use thirtyfour::Key;
use zipeek_e2e::harness::dom::DomSession;
use zipeek_e2e::page_objects::{
    WebDriverActions,
    settings::{self, Section},
};
use zipeek_e2e::{HarnessResult, ScenarioCase, ScenarioContext, SuiteKind, e2e_ensure, run_cases};

const NATIVE_FIXTURE: &str =
    include_str!("../fixtures/browser_probes/desktop_maintenance/native_bridge.js");
const LAYOUT: &str = include_str!("../fixtures/browser_probes/settings/provider_layout.js");

async fn provider_preferences(ctx: ScenarioContext, platform: &str) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.add_init_script(&format!(
        "window.__TAURI_OS_PLUGIN_INTERNALS__.platform = '{platform}';"
    ))
    .await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings").await?;
    settings::select_section(&ctx.driver, Section::Services).await?;
    let driver = &ctx.driver;
    let initial = settings::wait_for_remote_provider(driver, "initial preference", |state| {
        state["save_disabled"] == true && state["dirty"] == false
    })
    .await?;
    e2e_ensure!(initial["managed_option"] == (platform == "windows"));
    e2e_ensure!(initial["notice"] == false);
    driver
        .query_single("[data-remote-provider-configuration]")
        .await?
        .screenshot(
            &ctx.artifacts
                .join(format!("provider-{platform}-default.png")),
        )
        .await?;
    driver
        .click_css("[data-ai-provider-preference-option='remote']")
        .await?;
    driver.fill("[data-remote-host-address]", "8.8.8.8").await?;
    let invalid = settings::wait_for_remote_provider(driver, "invalid host", |state| {
        state["validation"].is_string() && state["save_disabled"] == true
    })
    .await?;
    e2e_ensure!(invalid["dirty"] == true && invalid["saved"] == initial["saved"]);
    driver
        .fill("[data-remote-host-address]", "192.168.1.123")
        .await?;
    driver.fill("[data-remote-host-port]", "0").await?;
    settings::wait_for_remote_provider(driver, "invalid port", |state| {
        state["validation"].is_string() && state["save_disabled"] == true
    })
    .await?;
    driver.fill("[data-remote-host-port]", "8443").await?;
    settings::wait_for_remote_provider(driver, "valid remote draft", |state| {
        state["save_disabled"] == false && state["origin"] == "https://192.168.1.123:8443"
    })
    .await?;
    if platform == "windows" {
        driver.click_css("[data-services-tab='managed']").await?;
        driver.query_single("[data-managed-service-list]").await?;
        driver.click_css("[data-services-tab='external']").await?;
        driver.query_single("[data-external-service]").await?;
        driver.click_css("[data-services-tab='general']").await?;
        settings::wait_for_remote_provider(driver, "draft retained across tabs", |state| {
            state["dirty"] == true && state["origin"] == "https://192.168.1.123:8443"
        })
        .await?;
    } else {
        e2e_ensure!(driver.find_all_css("[data-services-tab='managed'], [data-services-tab='external']").await?.is_empty());
    }
    driver.click_css("[data-remote-provider-save]").await?;
    let saved = settings::wait_for_remote_provider(driver, "remote saved", |state| {
        state["feedback"] == "saved" && state["dirty"] == false && state["save_disabled"] == true
    })
    .await?;
    driver.fill("[data-remote-host-port]", "9000").await?;
    settings::wait_for_remote_provider(driver, "edited remote", |state| {
        state["dirty"] == true && state["save_disabled"] == false
    })
    .await?;
    driver.execute("window.providerOriginalSetItem = Storage.prototype.setItem; Storage.prototype.setItem = function(key, value) { if (key === 'zipeek.preferences.v1') throw new DOMException('Fixture storage failure', 'QuotaExceededError'); return window.providerOriginalSetItem.call(this, key, value); };", vec![]).await?;
    driver.click_css("[data-remote-provider-save]").await?;
    let failed = settings::wait_for_remote_provider(driver, "failed preference save", |state| {
        state["feedback"] == "error" && state["dirty"] == true
    })
    .await?;
    driver.execute("Storage.prototype.setItem = window.providerOriginalSetItem; delete window.providerOriginalSetItem;", vec![]).await?;
    e2e_ensure!(failed["saved"] == saved["saved"] && failed["save_disabled"] == false);
    driver.fill("[data-remote-host-port]", "8443").await?;
    settings::wait_for_remote_provider(driver, "reverted remote", |state| {
        state["dirty"] == false && state["save_disabled"] == true
    })
    .await?;
    driver.refresh().await?;
    ctx.open_route("/settings").await?;
    settings::select_section(driver, Section::Services).await?;
    let restored = settings::wait_for_remote_provider(driver, "restored remote", |state| {
        state["provider"] == "remote" && state["dirty"] == false
    })
    .await?;
    e2e_ensure!(restored["saved"] == saved["saved"] && restored["port"] == "8443");
    for preset in ["lavender", "jade", "sunset", "midnight", "ink", "maple"] {
        for dark in [false, true] {
            driver.execute("document.documentElement.dataset.themePreset = arguments[0]; document.documentElement.classList.toggle('dark', arguments[1]);", vec![json!(preset), json!(dark)]).await?;
            for width in [280, 320, 390, 768, 1024, 1600] {
                ctx.viewport().viewport(width, 1000, width < 600).await?;
                let layout = driver.script(LAYOUT, vec![]).await?;
                for check in [
                    "fits",
                    "targets",
                    "icons",
                    "selected",
                    "save_compact",
                    "save_theme",
                    "notice",
                    "fields",
                ] {
                    e2e_ensure!(
                        layout[check] == true,
                        "Provider layout {platform}/{preset}/{dark}/{width}: {check}: {layout}"
                    );
                }
                if width == 390 || width == 1600 {
                    driver
                        .query_single("[data-remote-provider-configuration]")
                        .await?
                        .screenshot(
                            &ctx.artifacts
                                .join(format!("provider-{platform}-{preset}-{dark}-{width}.png")),
                        )
                        .await?;
                }
            }
        }
    }
    driver
        .query_single("[data-ai-provider-preference-option='remote']")
        .await?
        .send_keys(Key::Left)
        .await?;
    settings::wait_for_remote_provider(driver, "keyboard provider selection", |state| {
        state["provider"] != "remote" && state["notice"] == false && state["address"].is_null()
    })
    .await?;
    Ok(())
}

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new("desktop_provider_preference", |ctx| {
            provider_preferences(ctx, "windows")
        }),
        ScenarioCase::new("android_provider_preference", |ctx| {
            provider_preferences(ctx, "android")
        }),
    ]
}

#[tokio::test]
async fn services_provider_root() -> HarnessResult<()> {
    run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn services_provider_pages() -> HarnessResult<()> {
    run_cases(SuiteKind::Pages, scenarios()).await
}
