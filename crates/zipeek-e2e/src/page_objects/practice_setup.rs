use crate::e2e_ensure;
use crate::e2e_ensure_eq;
use thirtyfour::WebDriver;

use crate::{HarnessResult, ScenarioContext, page_objects::{WebDriverActions, selectors::practice}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseId {
    Speaking,
    CharacterHunt,
    WordMosaics,
    PictureVocabulary,
    SentenceTranslation,
    Matching,
    MultipleChoice,
}

impl ExerciseId {
    pub fn key(self) -> &'static str {
        match self {
            Self::Speaking => "speaking",
            Self::CharacterHunt => "character-hunt",
            Self::WordMosaics => "word-mosaics",
            Self::PictureVocabulary => "image-vocabulary",
            Self::SentenceTranslation => "sentence-translation",
            Self::Matching => "matching",
            Self::MultipleChoice => "multiple-choice",
        }
    }
}

pub struct PracticeSetup<'a> {
    context: &'a ScenarioContext,
}

impl<'a> PracticeSetup<'a> {
    pub fn new(context: &'a ScenarioContext) -> Self {
        Self { context }
    }

    pub async fn choose_only(&self, exercise: ExerciseId) -> HarnessResult<()> {
        self.context.open_route("/practice").await?;
        let driver = &self.context.driver;
        driver.click(practice::ADVANCED_PATH).await?;
        for tile in driver.find_all_css(practice::EXERCISE).await? {
            let id = tile.attr("data-practice-exercise").await?.ok_or("Exercise tile has no identity")?;
            let pressed = tile.attr("aria-pressed").await?;
            e2e_ensure!(matches!(pressed.as_deref(), Some("true" | "false")), "Exercise tile {id} has invalid selection state");
            if (pressed.as_deref() == Some("true")) != (id == exercise.key()) { tile.click().await?; }
        }
        let selected = driver.find_all_css(practice::SELECTED_EXERCISES).await?;
        e2e_ensure_eq!(selected.len(), 1, "Choose exactly one exercise");
        e2e_ensure_eq!(selected[0].attr("data-practice-exercise").await?.as_deref(), Some(exercise.key()));
        Ok(())
    }

    pub async fn configure(&self) -> HarnessResult<()> {
        self.context.driver.click(practice::CONFIGURE).await?;
        Ok(())
    }

    pub async fn start(&self, marker: &str) -> HarnessResult<String> {
        let driver = &self.context.driver;
        driver.click(practice::CONTINUE).await?;
        driver.query_single("[data-practice-step='vocabulary'][aria-current='step']").await?;
        driver.click(practice::CONTINUE).await?;
        driver.query_single("[data-practice-step='summary'][aria-current='step']").await?;
        driver.click("[data-practice-start]:not([disabled])").await?;
        driver.query_single(marker).await?;
        let url = driver.current_url().await?.to_string();
        e2e_ensure!(url.contains("#/practice/session/"), "Exercise must enter a saved UUID session: {url}");
        Ok(url)
    }

    pub async fn launch(&self, exercise: ExerciseId, marker: &str) -> HarnessResult<String> {
        self.choose_only(exercise).await?;
        self.configure().await?;
        self.start(marker).await
    }
}

pub async fn selected_count(driver: &WebDriver) -> HarnessResult<usize> {
    Ok(driver.find_all_css(practice::SELECTED_EXERCISES).await?.len())
}
