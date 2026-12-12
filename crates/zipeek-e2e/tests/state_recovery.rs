use thirtyfour::prelude::Key;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    page_objects::{
        WebDriverActions, browser,
        settings::{self, Section},
    },
};

const IMAGE_URL: &str = "[data-image-server-url]";
const IMAGE_RESET: &str = "[data-settings-image-server] [data-action='reset']";
const IMAGE_ALERT: &str = "[data-settings-image-server] [role='alert']";
const IMAGE_STATUS: &str = "[data-settings-image-server] [role='status']";
const IMAGE_HEALTH: &str = "button[aria-label='Check image service health']";

async fn image_endpoint(ctx: &ScenarioContext, value: &str) -> HarnessResult<()> {
    let input = ctx.driver.query_single(IMAGE_URL).await?;
    input.clear().await?;
    input.send_keys(value).await?;
    Ok(())
}

async fn profile_keyboard_moves_focus_and_selection(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    let first = driver.query_single("#profile-section-sets").await?;
    first.send_keys(Key::Left).await?;
    for (key, target) in [
        (None, "backup"),
        (Some(Key::Right), "sets"),
        (Some(Key::Right), "learning"),
        (Some(Key::Right), "drawer"),
        (Some(Key::End), "backup"),
        (Some(Key::Home), "sets"),
    ] {
        if let Some(key) = key {
            driver.active_element().await?.send_keys(key).await?;
        }
        let id = format!("profile-section-{target}");
        driver
            .query_single(format!("#{id}[aria-selected='true'][tabindex='0']"))
            .await?;
        e2e_ensure_eq!(
            driver.active_element().await?.attr("id").await?.as_deref(),
            Some(id.as_str())
        );
        e2e_ensure_eq!(
            driver
                .find_all_css("#profile-section-list [role='tab'][tabindex='0']")
                .await?
                .len(),
            1
        );
        let panel = driver.query_single("#profile-section-panel").await?;
        e2e_ensure_eq!(
            panel.attr("aria-labelledby").await?.as_deref(),
            Some(id.as_str())
        );
        e2e_ensure!(panel.is_displayed().await?);
    }
    driver
        .query_single("#profile-tab-word-sets")
        .await?
        .send_keys(Key::Left)
        .await?;
    for (key, target) in [
        (None, "sentence-sets"),
        (Some(Key::Right), "word-sets"),
        (Some(Key::Right), "character-sets"),
        (Some(Key::End), "sentence-sets"),
        (Some(Key::Home), "word-sets"),
        (Some(Key::Right), "character-sets"),
    ] {
        if let Some(key) = key {
            driver.active_element().await?.send_keys(key).await?;
        }
        let id = format!("profile-tab-{target}");
        driver
            .query_single(format!("#{id}[aria-selected='true'][tabindex='0']"))
            .await?;
        e2e_ensure_eq!(
            driver.active_element().await?.attr("id").await?.as_deref(),
            Some(id.as_str())
        );
        e2e_ensure_eq!(
            driver
                .find_all_css("#profile-tab-list [role='tab'][tabindex='0']")
                .await?
                .len(),
            1
        );
        let panel = driver.query_single("#profile-tab-panel").await?;
        e2e_ensure_eq!(
            panel.attr("aria-labelledby").await?.as_deref(),
            Some(id.as_str())
        );
    }
    driver.click("#profile-section-learning").await?;
    driver.click("#profile-tab-excluded-words").await?;
    driver.click("#profile-section-sets").await?;
    driver
        .query_single("#profile-tab-character-sets[aria-selected='true']")
        .await?;
    driver.click("#profile-section-learning").await?;
    driver
        .query_single("#profile-tab-excluded-words[aria-selected='true']")
        .await?;
    driver.click("#profile-section-backup").await?;
    e2e_ensure!(driver.find_all_css("#profile-tab-list").await?.is_empty());
    ctx.checkpoint("profile-keyboard-wrap-home-end").await
}

async fn invalid_image_urls_preserve_saved_endpoint(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=images").await?;
    settings::select_section(&ctx.driver, Section::Images).await?;
    image_endpoint(&ctx, &ctx.image_url).await?;
    ctx.driver
        .execute("document.activeElement.blur();", vec![])
        .await?;
    ctx.driver.query_single(IMAGE_STATUS).await?;
    for invalid in [
        "javascript:alert(1)",
        "http://user:secret@127.0.0.1:1431",
        "http://127.0.0.1:1431?token=secret",
    ] {
        image_endpoint(&ctx, invalid).await?;
        ctx.driver
            .execute("document.activeElement.blur();", vec![])
            .await?;
        let alert = ctx.driver.query_single(IMAGE_ALERT).await?;
        e2e_ensure!(!alert.text().await?.trim().is_empty());
        e2e_ensure_eq!(
            browser::preference(&ctx.driver, "image_server_url").await?,
            Some(ctx.image_url.clone().into()),
            "Invalid endpoint must not overwrite the last saved URL"
        );
    }
    ctx.driver.refresh().await?;
    settings::select_section(&ctx.driver, Section::Images).await?;
    e2e_ensure_eq!(
        ctx.driver
            .query_single(IMAGE_URL)
            .await?
            .prop("value")
            .await?
            .as_deref(),
        Some(ctx.image_url.as_str())
    );
    ctx.checkpoint("image-invalid-configuration-preserves-saved-url")
        .await
}

async fn image_reset_persists_default(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=images").await?;
    settings::select_section(&ctx.driver, Section::Images).await?;
    image_endpoint(&ctx, &ctx.image_url).await?;
    ctx.driver
        .execute("document.activeElement.blur();", vec![])
        .await?;
    ctx.driver.query_single(IMAGE_STATUS).await?;
    ctx.driver.click(IMAGE_RESET).await?;
    ctx.driver
        .query_with_text(IMAGE_STATUS, "Default endpoint restored")
        .await?;
    e2e_ensure_eq!(
        ctx.driver
            .query_single(IMAGE_URL)
            .await?
            .prop("value")
            .await?
            .as_deref(),
        Some("https://localhost:1431")
    );
    ctx.driver.refresh().await?;
    settings::select_section(&ctx.driver, Section::Images).await?;
    e2e_ensure_eq!(
        ctx.driver
            .query_single(IMAGE_URL)
            .await?
            .prop("value")
            .await?
            .as_deref(),
        Some("https://localhost:1431")
    );
    ctx.checkpoint("image-reset-default-survives-reload").await
}

async fn preview_backend_is_rejected_without_disabling_retry(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    ctx.open_route("/settings?section=images").await?;
    settings::select_section(&ctx.driver, Section::Images).await?;
    image_endpoint(&ctx, &ctx.image_url).await?;
    for _ in 0..2 {
        ctx.driver.click(IMAGE_HEALTH).await?;
        ctx.driver
            .query_with_text(IMAGE_ALERT, "Preview-only backend")
            .await?;
        ctx.driver
            .query_single(format!("{IMAGE_HEALTH}:not([disabled])"))
            .await?;
    }
    e2e_ensure!(
        ctx.driver
            .find_all_css("[data-settings-image-server] img")
            .await?
            .is_empty()
    );
    ctx.checkpoint("preview-backend-rejected-retry-available")
        .await
}

async fn theme_preset_survives_reload(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=appearance").await?;
    settings::select_section(&ctx.driver, Section::Appearance).await?;
    let choices = ctx.driver.find_all_css("[data-background-preset]").await?;
    e2e_ensure!(choices.len() >= 2);
    let target = choices.last().ok_or("No theme presets")?;
    let key = target
        .attr("data-background-preset")
        .await?
        .ok_or("Preset lacks identity")?;
    target.click().await?;
    ctx.driver
        .query_single(format!("html[data-theme-preset='{key}']"))
        .await?;
    e2e_ensure_eq!(
        browser::preference(&ctx.driver, "preset").await?,
        Some(key.clone().into())
    );
    ctx.driver.refresh().await?;
    ctx.driver
        .query_single(format!("html[data-theme-preset='{key}']"))
        .await?;
    settings::select_section(&ctx.driver, Section::Appearance).await?;
    e2e_ensure_eq!(
        ctx.driver
            .find_all_css("[data-background-preset][aria-pressed='true']")
            .await?
            .len(),
        1
    );
    ctx.driver
        .query_single(format!(
            "[data-background-preset='{key}'][aria-pressed='true']"
        ))
        .await?;
    ctx.checkpoint("theme-preset-persisted-and-rendered").await
}

async fn missing_session_recovers_without_starting_an_exercise(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    ctx.open_route("/practice/session/00000000-0000-4000-8000-000000000001")
        .await?;
    let unavailable = ctx
        .driver
        .query_single("[data-component='practice-session-unavailable']")
        .await?;
    e2e_ensure_eq!(
        unavailable.attr("data-session-error").await?.as_deref(),
        Some("not-found")
    );
    e2e_ensure!(
        ctx.driver
            .find_all_css("[data-practice-local-session]")
            .await?
            .is_empty()
    );
    e2e_ensure_eq!(
        unavailable
            .find(thirtyfour::By::Css("h1"))
            .await?
            .text()
            .await?,
        "Session not found"
    );
    e2e_ensure!(
        ctx.driver
            .find_all_css("[data-practice-session-restore-retry]")
            .await?
            .is_empty()
    );
    unavailable
        .find(thirtyfour::By::Css(
            "a[href='#/practice'] span[title='Back to Practice setup'] .sr-only",
        ))
        .await?;
    unavailable
        .find(thirtyfour::By::Css("a[href='#/practice']"))
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-component='practice-setup-page']")
        .await?;
    e2e_ensure!(
        ctx.driver
            .find_all_css("[data-practice-local-session]")
            .await?
            .is_empty()
    );
    ctx.checkpoint("missing-session-explicit-setup-recovery")
        .await
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run(
            "profile-keyboard-wrap-home-end",
            profile_keyboard_moves_focus_and_selection,
        )
        .await?;
    harness
        .run(
            "image-invalid-url-persistence",
            invalid_image_urls_preserve_saved_endpoint,
        )
        .await?;
    harness
        .run("image-reset-reload", image_reset_persists_default)
        .await?;
    harness
        .run(
            "image-preview-only-retry",
            preview_backend_is_rejected_without_disabling_retry,
        )
        .await?;
    harness
        .run("theme-preset-reload", theme_preset_survives_reload)
        .await?;
    harness
        .run(
            "missing-session-recovery",
            missing_session_recovers_without_starting_an_exercise,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn state_recovery_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn state_recovery_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
