use crate::{HarnessResult, page_objects::WebDriverActions};
use thirtyfour::WebDriver;

#[derive(Clone, Debug)]
pub enum VocabularyPreset {
    Dictionary,
    WordSet { reference: String },
}

impl VocabularyPreset {
    pub async fn apply(&self, driver: &WebDriver) -> HarnessResult<()> {
        if driver.find_all_css("[data-vocabulary-dictionary]").await?.is_empty() {
            return match self { Self::Dictionary => Ok(()), Self::WordSet { .. } => Err("Exercise has no vocabulary material".into()) };
        }
        let dictionary = driver.query_single("[data-vocabulary-dictionary]").await?;
        let enabled = dictionary.attr("aria-pressed").await?.as_deref() == Some("true");
        match self {
            Self::Dictionary => {
                if !enabled { dictionary.click().await?; }
                if !driver.find_all_css("[data-material-dictionary-only]").await?.is_empty() { driver.click("[data-material-dictionary-only]").await?; }
            }
            Self::WordSet { reference } => {
                if enabled { dictionary.click().await?; }
                let search = driver.query_single("#practice-collections").await?;
                search.click().await?;
                search.send_keys(reference).await?;
                driver.click(&format!("[data-material-option='personal:{reference}']")).await?;
                driver.query_single(&format!("[data-material-selected='personal:{reference}']")).await?;
            }
        }
        Ok(())
    }
}
