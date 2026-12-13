use zipeek_e2e::{
    HarnessResult,
    harness::{
        android::{AndroidConfig, AndroidHarness},
        dom::DomSession,
    },
    journeys::search_dictionary,
    page_objects::{browser, database, settings::{self, Section}},
};

#[tokio::test]
#[ignore = "Runs against a selected Android device and its existing Zipeek development installation"]
async fn android_application() -> HarnessResult<()> {
    let mut harness = AndroidHarness::start(AndroidConfig::from_environment()?).await?;
    harness
        .run("native-lifecycle", |session| {
            Box::pin(async move {
                session.native().await?;
                let initial_pid = session.device.pid().await?;
                session.checkpoint("native-before-background").await?;
                session.device.background().await?;
                session.device.launch().await?;
                if session.device.pid().await? != initial_pid {
                    return Err("Zipeek unexpectedly restarted while backgrounded".into());
                }
                session.device.restart().await?;
                if session.device.pid().await? == initial_pid {
                    return Err("Zipeek force-stop did not replace the process".into());
                }
                session.device.debug_webview().await?;
                session.checkpoint("native-after-restart").await
            })
        })
        .await?;
    harness
        .run("native-webview-startup", |session| {
            Box::pin(async move {
                session.native().await?;
                session.checkpoint("native-startup").await?;
                session.webview().await?;
                let ipc = session
                    .client
                    .script(
                        "return typeof window.__TAURI_INTERNALS__?.invoke === 'function';",
                        vec![],
                    )
                    .await?;
                if ipc != true {
                    return Err("Android frontend has no real Tauri IPC".into());
                }
                database::enter_application(&session.client).await?;
                database::wait_ready(&session.client).await?;
                session.checkpoint("database-ready").await
            })
        })
        .await?;
    harness
        .run("dictionary-search", |session| {
            Box::pin(async move {
                session.webview().await?;
                search_dictionary(&session.client, "你好", "你好").await?;
                session.checkpoint("dictionary-search").await
            })
        })
        .await?;
    harness
        .run("background-foreground", |session| {
            Box::pin(async move {
                session.device.background().await?;
                session.device.launch().await?;
                session.webview().await?;
                database::wait_ready(&session.client).await?;
                session.checkpoint("foreground").await
            })
        })
        .await?;
    harness
        .run("restart-persistence", |session| {
            Box::pin(async move {
                session.webview().await?;
                session
                    .client
                    .script(
                        "localStorage.setItem('zipeek.e2e.restart', 'retained'); return true;",
                        vec![],
                    )
                    .await?;
                session.native().await?;
                session.device.restart().await?;
                session.webview().await?;
                let saved = session
                    .client
                    .script("return localStorage.getItem('zipeek.e2e.restart');", vec![])
                    .await?;
                session
                    .client
                    .script(
                        "localStorage.removeItem('zipeek.e2e.restart'); return true;",
                        vec![],
                    )
                    .await?;
                if saved != "retained" {
                    return Err(format!("Local storage did not survive restart: {saved}").into());
                }
                database::wait_ready(&session.client).await
            })
        })
        .await?;
    harness
        .run("mobile-settings-provider", |session| {
            Box::pin(async move {
                session.webview().await?;
                database::enter_application(&session.client).await?;
                database::wait_ready(&session.client).await?;
                let driver = &session.client;
                browser::navigate_hash(driver, "/settings").await?;
                settings::select_section(driver, Section::Services).await?;
                let initial = settings::wait_for_remote_provider(driver, "form", |state| {
                    state["transport"] == "pending"
                }).await?;
                if initial["managed_option"] != false || initial["managed_services"] != false || initial["updates"] != false {
                    return Err(format!("Android exposed desktop-only service controls: {initial}").into());
                }
                let previous = initial["saved"].clone();
                let result: HarnessResult<()> = async {
                    driver.click_css("[data-ai-provider-preference-option='remote']").await?;
                    settings::wait_for_remote_provider(driver, "remote selected", |state| {
                        state["provider"] == "remote" && state["address"].is_string()
                    }).await?;
                    driver.fill("[data-remote-host-address]", "8.8.8.8").await?;
                    driver.fill("[data-remote-host-port]", "8443").await?;
                    let invalid = settings::wait_for_remote_provider(driver, "invalid host", |state| {
                        state["validation"].is_string() && state["save_disabled"] == true
                    }).await?;
                    if invalid["saved"] != previous {
                        return Err(format!("Invalid remote host changed preferences: {invalid}").into());
                    }
                    driver.fill("[data-remote-host-address]", "192.168.1.123").await?;
                    driver.fill("[data-remote-host-port]", "0").await?;
                    let invalid = settings::wait_for_remote_provider(driver, "invalid port", |state| {
                        state["validation"].is_string() && state["save_disabled"] == true
                    }).await?;
                    if invalid["saved"] != previous {
                        return Err(format!("Invalid port changed preferences: {invalid}").into());
                    }
                    driver.fill("[data-remote-host-port]", "8443").await?;
                    driver.click_css("[data-remote-provider-save]").await?;
                    settings::wait_for_remote_provider(driver, "save", |state| {
                        state["feedback"] == "saved"
                            && state["origin"] == "https://192.168.1.123:8443"
                            && state["saved"]["kind"] == "remote"
                            && state["saved"]["host"]["address"] == "192.168.1.123"
                            && state["saved"]["host"]["port"] == 8443
                    }).await?;
                    driver.fill("[data-remote-host-port]", "9443").await?;
                    settings::wait_for_remote_provider(driver, "unsaved port edit", |state| {
                        state["feedback"].is_null()
                            && state["origin"] == "https://192.168.1.123:9443"
                            && state["saved"]["host"]["port"] == 8443
                    }).await?;
                    settings::select_section(driver, Section::Appearance).await?;
                    settings::select_section(driver, Section::Services).await?;
                    settings::wait_for_remote_provider(driver, "reopen saved settings", |state| {
                        state["provider"] == "remote"
                            && state["address"] == "192.168.1.123"
                            && state["port"] == "8443"
                            && state["transport"] == "pending"
                    }).await?;
                    session.checkpoint("remote-provider-preference").await
                }.await;
                let restored = driver.script(
                    "const key = 'zipeek.preferences.v1'; const value = JSON.parse(localStorage.getItem(key) || '{}'); value.ai_provider_preference = arguments[0]; localStorage.setItem(key, JSON.stringify(value)); return true;",
                    vec![previous],
                ).await;
                result?;
                restored?;
                browser::navigate_hash(driver, "/settings").await
            })
        })
        .await?;
    harness.finish().await
}

#[tokio::test]
#[ignore = "Destructively clears only the selected device's com.jozef.zipeek data"]
async fn android_fresh_install_data() -> HarnessResult<()> {
    let mut harness = AndroidHarness::start(AndroidConfig::from_environment()?).await?;
    harness.device.clear_data().await?;
    harness.device.launch().await?;
    harness
        .run("fresh-data-extraction", |session| {
            Box::pin(async move {
                session.webview().await?;
                database::enter_application(&session.client).await?;
                database::wait_ready(&session.client).await?;
                session.checkpoint("fresh-database-ready").await
            })
        })
        .await?;
    harness.finish().await
}
