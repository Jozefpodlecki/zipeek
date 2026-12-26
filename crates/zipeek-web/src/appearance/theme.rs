use crate::settings::PreferencesService;
use zipeek_browser::document::*;

use zipeek_plugin_web::contexts::appearance::Theme;

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeManager {
    browser_document: BrowserDocument,
    preferences: PreferencesService,
}

impl ThemeManager {
    pub fn new(browser_document: BrowserDocument, preferences: PreferencesService) -> Self {
        Self {
            browser_document,
            preferences,
        }
    }

    pub fn browser_document(&self) -> &BrowserDocument {
        &self.browser_document
    }

    pub fn preferences(&self) -> &PreferencesService {
        &self.preferences
    }

    pub fn load(&self) -> Theme {
        if self.preferences.read().dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    pub async fn save(&self, theme: Theme) -> Result<(), String> {
        self.preferences
            .update(|settings| {
                settings.dark = theme.is_dark();
            })
            .await
    }

    pub fn apply(&self, theme: Theme) -> Result<(), BrowserDocumentError> {
        self.browser_document
            .toggle_root_class("dark", theme.is_dark())?;
        self.browser_document
            .toggle_body_class("dark", theme.is_dark())?;
        Ok(())
    }
}
