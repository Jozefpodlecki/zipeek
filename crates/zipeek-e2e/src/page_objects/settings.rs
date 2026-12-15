use crate::{HarnessResult, harness::dom::DomSession, js_scripts::settings::{NAVIGATION_STATE, REMOTE_PROVIDER_STATE}};
use crate::page_objects::WebDriverActions;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use thirtyfour::prelude::*;
use tokio::time::{Instant, sleep};

pub const PAGE: &str = "[data-component='settings-page']";
pub const ACTIVE_PANEL: &str = "[data-settings-active-panel]";
pub const FONT_CHOICES: &str = "[data-hanzi-font-options]";
pub const BACK: &str = "[data-settings-back]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Section {
    Appearance,
    Presentation,
    Characters,
    Ai,
    Images,
    Exercises,
    Speech,
    Learning,
    Database,
    Reset,
    Services,
    Updates,
}

impl Section {
    pub const BROWSER: [Self; 9] = [
        Self::Appearance,
        Self::Presentation,
        Self::Characters,
        Self::Ai,
        Self::Images,
        Self::Exercises,
        Self::Speech,
        Self::Learning,
        Self::Reset,
    ];

    pub const ALL: [Self; 12] = [
        Self::Appearance,
        Self::Presentation,
        Self::Characters,
        Self::Ai,
        Self::Images,
        Self::Exercises,
        Self::Speech,
        Self::Learning,
        Self::Database,
        Self::Reset,
        Self::Services,
        Self::Updates,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Presentation => "presentation",
            Self::Characters => "characters",
            Self::Ai => "ai",
            Self::Images => "images",
            Self::Exercises => "exercises",
            Self::Speech => "speech",
            Self::Learning => "learning",
            Self::Database => "database",
            Self::Reset => "reset",
            Self::Services => "services",
            Self::Updates => "updates",
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct NavigationState {
    pub section: Option<String>,
    pub view: Option<String>,
    pub navigation_visible: bool,
    pub panel_visible: bool,
    pub back_visible: bool,
    pub target_present: bool,
    pub target_visible: bool,
    pub target_current: bool,
}

impl NavigationState {
    pub fn section_open(&self, section: Section) -> bool {
        self.view.as_deref() == Some("section")
            && self.section.as_deref() == Some(section.key())
            && self.panel_visible
            && self.target_current
    }

    pub fn compact_overview(&self) -> bool {
        self.view.as_deref() == Some("overview")
            && self.navigation_visible
            && !self.panel_visible
            && !self.back_visible
    }
}

pub async fn wait_for_navigation(
    driver: &impl DomSession,
    section: Section,
    description: &str,
    predicate: impl Fn(&NavigationState) -> bool + Send,
) -> HarnessResult<NavigationState> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let value = driver.script(NAVIGATION_STATE, vec![section.key().into()]).await?;
        let state: NavigationState = serde_json::from_value(value)
            .map_err(|error| format!("Cannot decode Settings navigation state: {error}"))?;
        if predicate(&state) {
            return Ok(state);
        }
        if Instant::now() >= deadline {
            return Err(format!("Settings {description} did not settle: {state:?}").into());
        }
        sleep(Duration::from_millis(100)).await;
    }
}

pub async fn select_section(driver: &impl DomSession, section: Section) -> HarnessResult<()> {
    let state = wait_for_navigation(driver, section, "page", |state| {
        state.view.is_some() && (state.navigation_visible || state.panel_visible)
    }).await?;
    if state.section_open(section) {
        return Ok(());
    }
    if !state.target_present {
        return Err(format!("Settings section {} is not available", section.key()).into());
    }
    if !state.target_visible {
        if !state.back_visible {
            return Err(format!("Settings navigation is inaccessible: {state:?}").into());
        }
        driver.click_css(BACK).await?;
        wait_for_navigation(driver, section, "overview", |state| {
            state.view.as_deref() == Some("overview") && state.target_visible
        }).await?;
    }
    let selector = format!("[data-settings-tab-button='{}']", section.key());
    driver.click_css(&selector).await?;
    wait_for_navigation(driver, section, "selected section", |state| state.section_open(section)).await?;
    Ok(())
}

pub async fn wait_for_remote_provider(
    driver: &impl DomSession,
    description: &str,
    predicate: impl Fn(&Value) -> bool + Send,
) -> HarnessResult<Value> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let state = driver.script(REMOTE_PROVIDER_STATE, vec![]).await?;
        if predicate(&state) {
            return Ok(state);
        }
        if Instant::now() >= deadline {
            return Err(format!("Remote provider {description} did not settle: {state}").into());
        }
        sleep(Duration::from_millis(100)).await;
    }
}

pub async fn choose_font(driver: &WebDriver, key: &str) -> HarnessResult<()> {
    select_section(driver, Section::Characters).await?;
    let selector = format!("[data-hanzi-font-option='{key}']");
    driver
        .query_named(&selector, "Settings - choose font")
        .await?
        .click()
        .await?;
    driver
        .query_named(
            &format!("{selector}[aria-pressed='true']"),
            "Settings - choose font",
        )
        .await?;
    driver
        .query_named(
            &format!("html[data-hanzi-font='{key}']"),
            "Selected Chinese font applied to document",
        )
        .await?;
    Ok(())
}

pub async fn choose_character_size(driver: &WebDriver, key: &str) -> HarnessResult<()> {
    select_section(driver, Section::Characters).await?;
    let selector = format!("[data-character-size-option='{key}']");
    driver
        .query_named(&selector, "Settings - choose character size")
        .await?
        .click()
        .await?;
    driver
        .query_named(
            &format!("{selector}[aria-pressed='true']"),
            "Settings - choose character size",
        )
        .await?;
    driver
        .query_named(
            &format!("html[data-character-size='{key}']"),
            "Character size applied to document",
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Section;
    use std::collections::BTreeSet;

    #[test]
    fn every_settings_section_has_a_unique_nonempty_key() {
        let keys: Vec<_> = Section::ALL.into_iter().map(Section::key).collect();
        assert!(!keys.is_empty());
        assert!(keys.iter().all(|key| !key.is_empty()));
        let unique: BTreeSet<_> = keys.iter().copied().collect();
        assert_eq!(unique.len(), keys.len());
    }
}
