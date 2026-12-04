use crate::{HarnessResult, page_objects::WebDriverActions};
use thirtyfour::components::SelectElement;
use thirtyfour::prelude::*;

#[derive(Clone, Debug)]
pub enum VocabularyPreset {
    Dictionary,
    WordSet { reference: String },
}

impl VocabularyPreset {
    pub async fn apply(&self, driver: &WebDriver) -> HarnessResult<()> {
        match self {
            Self::Dictionary => driver.click("[data-vocabulary-dictionary]").await?,
            Self::WordSet { reference } => {
                driver.click("[data-vocabulary-personal]").await?;
                let select = driver.query_single("[data-vocabulary-set]").await?;
                SelectElement::new(&select)
                    .await?
                    .select_by_value(reference)
                    .await?;
                let selected = select
                    .value()
                    .await?
                    .ok_or("Word Set selector has no value")?;
                crate::e2e_ensure_eq!(
                    selected,
                    reference.as_str(),
                    "Practice must select the requested Word Set"
                );
            }
        }
        Ok(())
    }
}
