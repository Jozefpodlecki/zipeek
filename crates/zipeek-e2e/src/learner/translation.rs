use crate::page_objects::settings::select_section;

use crate::js_scripts::translation::TRANSLATION_CONFIGURE_ENDPOINT_01;
use crate::js_scripts::translation::TRANSLATION_CONFIGURE_ENDPOINT_02;
use crate::js_scripts::translation::TRANSLATION_OPEN_FROM_PRACTICE_WITH_COUNT_01;
use crate::page_objects::settings::Section;

use crate::page_objects::WebElementQueryActions;
use crate::page_objects::{WebDriverActions, selectors::practice};
use std::time::Duration;

use crate::{HarnessResult, ScenarioContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleTile {
    pub index: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationObservation {
    pub source: String,
    pub target_language: String,
    pub available_tiles: Vec<VisibleTile>,
}

impl TranslationObservation {
    pub fn tiles_for_answer(&self, expected: &str) -> Result<Vec<&VisibleTile>, String> {
        let mut ordered = Vec::new();
        let mut used = vec![false; self.available_tiles.len()];
        if arrange_tiles(
            &self.available_tiles,
            expected,
            self.target_language == "en",
            &mut used,
            &mut ordered,
        ) {
            Ok(ordered)
        } else {
            Err(format!(
                "Visible tiles cannot reconstruct the fixture answer {expected:?}"
            ))
        }
    }
}

fn arrange_tiles<'a>(
    tiles: &'a [VisibleTile],
    remaining: &str,
    spaced: bool,
    used: &mut [bool],
    ordered: &mut Vec<&'a VisibleTile>,
) -> bool {
    if ordered.len() == tiles.len() {
        return remaining.is_empty();
    }
    let remaining = if spaced && !ordered.is_empty() {
        let Some(remaining) = remaining.strip_prefix(' ') else {
            return false;
        };
        remaining
    } else {
        remaining
    };
    for (position, tile) in tiles.iter().enumerate() {
        if used[position] || tile.text.is_empty() {
            continue;
        }
        let Some(next) = remaining.strip_prefix(&tile.text) else {
            continue;
        };
        used[position] = true;
        ordered.push(tile);
        if arrange_tiles(tiles, next, spaced, used, ordered) {
            return true;
        }
        ordered.pop();
        used[position] = false;
    }
    false
}

pub struct TranslationPage<'a> {
    context: &'a ScenarioContext,
}

impl<'a> TranslationPage<'a> {
    pub fn new(context: &'a ScenarioContext) -> Self {
        Self { context }
    }

    pub async fn configure(&self, model: &str) -> HarnessResult<()> {
        self.configure_endpoint(model, &self.context.ai_url).await
    }

    pub async fn configure_endpoint(&self, model: &str, url: &str) -> HarnessResult<()> {
        let driver = &self.context.driver;
        let previous_url = driver.current_url().await?;
        driver.goto(self.context.url("/#/settings")).await?;
        select_section(driver, Section::Ai).await?;
        let updated = driver
            .execute_async(
                TRANSLATION_CONFIGURE_ENDPOINT_01,
                vec![serde_json::json!(url), serde_json::json!(model)],
            )
            .await?
            .convert::<bool>()?;
        if !updated {
            return Err("AI Settings inputs were not rendered".into());
        }
        let saved = driver
            .execute(TRANSLATION_CONFIGURE_ENDPOINT_02, vec![])
            .await?
            .convert::<serde_json::Value>()?;
        if saved["model"].as_str() != Some(model) || saved["url"].as_str() != Some(url) {
            return Err(format!("AI Settings were not persisted: {saved}").into());
        }
        driver.goto(previous_url.as_str()).await?;
        Ok(())
    }

    pub async fn open_from_practice(&self, direction: &str) -> HarnessResult<()> {
        self.open_from_practice_with_count(direction, 5).await
    }

    pub async fn open_from_practice_with_count(
        &self,
        direction: &str,
        count: usize,
    ) -> HarnessResult<()> {
        if !matches!(count, 0 | 5 | 10) {
            return Err("Translation count must be Endless, 5 or 10".into());
        }
        if !matches!(direction, "mixed" | "zh-to-en" | "en-to-zh") {
            return Err(format!("Unsupported translation direction: {direction}").into());
        }
        let driver = &self.context.driver;
        driver.goto(self.context.url("/#/practice")).await?;
        driver.click(practice::ADVANCED_PATH).await?;
        driver.click(practice::SENTENCE_TRANSLATION).await?;
        let selected_exercises = driver.find_all_css(practice::SELECTED_EXERCISES).await?;
        if selected_exercises.len() != 1 {
            return Err(format!(
                "Expected only Sentence translation, found {} selected exercises",
                selected_exercises.len()
            )
            .into());
        }

        driver.click(practice::CONFIGURE).await?;
        driver
            .query_single("[data-translation-direction-setup]")
            .await?;
        driver
            .query_single(format!(
                "[data-translation-direction-setup] [data-translation-direction='{direction}']"
            ))
            .await?
            .click()
            .await?;
        let selected = driver
            .query_single(format!(
                "[data-translation-direction-setup] [data-translation-direction='{direction}'][aria-pressed='true']"
            ))
            .await?;
        if selected.attr("aria-pressed").await?.as_deref() != Some("true") {
            return Err("Practice did not select the requested translation direction".into());
        }
        driver
            .query_single("[data-practice-continue]:not([disabled])")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-practice-step-panel='vocabulary']")
            .await?;
        let selected_band = driver
            .query_single("[data-vocabulary-panel='source'] [role='group'][aria-label$='levels'] button[aria-pressed='true']")
            .await?;
        if selected_band.text().await? != "1" {
            return Err("Translation setup must initially select HSK level 1".into());
        }
        driver
            .query_single("[data-practice-continue]:not([disabled])")
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-translation-setup-count]")
            .await?;
        let label = match count {
            0 => "∞",
            5 => "5",
            10 => "10",
            _ => unreachable!(),
        };
        driver
            .query_single(format!("[data-setup-choice='{label}']"))
            .await?
            .click()
            .await?;
        driver
            .query_single("[data-translation-setup-start]:not([disabled])")
            .await?
            .click()
            .await?;
        driver
            .query_wait_single(
                "[data-practice-local-session]",
                Duration::from_secs(30),
                Duration::from_millis(100),
            )
            .await?;
        let url = driver.current_url().await?;
        if !url.as_str().contains("/practice/session/") {
            return Err(format!("Practice did not create a resumable translation: {url}").into());
        }
        let stored = driver
            .execute(TRANSLATION_OPEN_FROM_PRACTICE_WITH_COUNT_01, vec![])
            .await?
            .convert::<Vec<serde_json::Value>>()?;
        let saved = stored
            .iter()
            .find(|session| {
                session["steps"].as_array().is_some_and(|steps| {
                    steps
                        .iter()
                        .all(|step| step["exercise_id"] == "sentence-translation")
                })
            })
            .ok_or("Practice did not persist the translation plan")?;
        let expected_steps = if count == 0 { 3 } else { count };
        if saved["exercise_configurations"]["sentence-translation"]["settings"]["direction"]
            .as_str()
            != Some(direction)
            || saved["steps"]
                .as_array()
                .is_none_or(|steps| steps.len() != expected_steps)
            || saved["session_mode"] != (if count == 0 { "endless" } else { "fixed" })
        {
            return Err(format!(
                "Practice did not persist the selected direction and count: {saved}"
            )
            .into());
        }
        if !driver.find_all_css(
            "[data-ai-model], [data-ai-endpoint], [data-translation-source], [data-translation-direction]"
        ).await?.is_empty() {
            return Err("Exercise exposes configuration controls owned by Settings or Practice".into());
        }
        Ok(())
    }

    pub async fn generate(&self) -> HarnessResult<()> {
        let driver = &self.context.driver;
        driver.query_single("[data-practice-local-session]").await?;
        let ready = driver
            .query_wait_first(
                "[data-practice-generation-error], [data-generated-translation] [data-bank-tile]",
                Duration::from_secs(180),
                Duration::from_millis(200),
            )
            .await?;
        if ready
            .attr("data-practice-generation-error")
            .await?
            .is_some()
        {
            return Err(format!("Sentence generation failed: {}", ready.text().await?).into());
        }
        Ok(())
    }

    pub async fn observe(&self) -> HarnessResult<TranslationObservation> {
        let driver = &self.context.driver;
        let sentence = driver
            .find_css("[data-generated-translation-source]")
            .await?;
        let source = sentence.text().await?;
        let source_language = sentence.attr("lang").await?;
        let target_language = match source_language.as_deref() {
            Some("zh" | "zh-Hans") => "en",
            Some("en") => "zh",
            other => return Err(format!("Unexpected translation source language {other:?}").into()),
        }
        .to_owned();
        let mut available_tiles = Vec::new();
        for element in driver
            .find_all_css("[data-generated-translation] [data-bank-tile]")
            .await?
        {
            let raw_index = element
                .attr("data-bank-tile")
                .await?
                .ok_or("Missing tile index")?;
            let index = raw_index
                .parse::<usize>()
                .map_err(|error| format!("Invalid tile index: {error}"))?;
            let text = element.text().await?;
            if available_tiles
                .iter()
                .any(|tile: &VisibleTile| tile.index == index)
                || text.trim().is_empty()
            {
                return Err("Translation tiles must have distinct indices and visible text".into());
            }
            available_tiles.push(VisibleTile { index, text });
        }
        if source.trim().is_empty() || available_tiles.is_empty() {
            return Err("Incomplete learner-visible translation observation".into());
        }
        Ok(TranslationObservation {
            source,
            target_language,
            available_tiles,
        })
    }

    pub async fn select_tile(&self, tile: &VisibleTile) -> HarnessResult<()> {
        self.context
            .driver
            .find_css(format!(
                "[data-generated-translation] [data-bank-tile='{}']",
                tile.index
            ))
            .await?
            .click()
            .await?;
        Ok(())
    }

    pub async fn check(&self) -> HarnessResult<String> {
        let driver = &self.context.driver;
        driver
            .find_css("[data-generated-translation-submit]:not([disabled])")
            .await?
            .click()
            .await?;
        let feedback = driver
            .query_wait_single(
                "[data-generated-translation-feedback], [data-generated-translation-error]",
                Duration::from_secs(180),
                Duration::from_millis(200),
            )
            .await?;
        if feedback
            .attr("data-generated-translation-error")
            .await?
            .is_some()
        {
            return Err(format!("Sentence evaluation failed: {}", feedback.text().await?).into());
        }
        feedback
            .find_css("[data-generated-translation-result]")
            .await?
            .attr("data-generated-translation-result")
            .await?
            .ok_or_else(|| "Translation feedback result missing".into())
    }

    pub async fn continue_after_feedback(&self) -> HarnessResult<()> {
        self.context
            .driver
            .find_css("[data-generated-translation-next] [data-practice-continue]")
            .await?
            .click()
            .await?;
        Ok(())
    }

    pub async fn wait_for_practice_progress(&self, question: usize) -> HarnessResult<()> {
        self.context
            .driver
            .query_wait_single(
                format!("[data-practice-exercise-frame][aria-label='Exercise {question} of 5']"),
                Duration::from_secs(30),
                Duration::from_millis(100),
            )
            .await?;
        Ok(())
    }

    pub async fn wait_for_question(&self, question: usize) -> HarnessResult<()> {
        self.wait_for_practice_progress(question).await?;
        self.generate().await
    }
}

#[cfg(test)]
mod tests {
    use super::{TranslationObservation, VisibleTile};

    fn observation(language: &str, words: &[&str]) -> TranslationObservation {
        TranslationObservation {
            source: "Fixture source".into(),
            target_language: language.into(),
            available_tiles: words
                .iter()
                .enumerate()
                .map(|(index, text)| VisibleTile {
                    index,
                    text: (*text).into(),
                })
                .collect(),
        }
    }

    #[test]
    fn orders_visible_english_words_without_solution_metadata() {
        let observation = observation("en", &["word.", "this", "I", "study"]);
        let indices = observation
            .tiles_for_answer("I study this word.")
            .unwrap()
            .into_iter()
            .map(|tile| tile.index)
            .collect::<Vec<_>>();
        assert_eq!(indices, [2, 3, 1, 0]);
    }

    #[test]
    fn repeated_words_keep_distinct_occurrences() {
        let observation = observation("en", &["go", "I", "go", "home."]);
        let indices = observation
            .tiles_for_answer("I go go home.")
            .unwrap()
            .into_iter()
            .map(|tile| tile.index)
            .collect::<Vec<_>>();
        assert_eq!(indices, [1, 0, 2, 3]);
        assert!(observation.tiles_for_answer("I go home.").is_err());
    }

    #[test]
    fn chinese_tiles_can_backtrack_over_overlapping_prefixes() {
        let observation = observation("zh", &["甲", "甲乙", "乙丙"]);
        let indices = observation
            .tiles_for_answer("甲乙甲乙丙")
            .unwrap()
            .into_iter()
            .map(|tile| tile.index)
            .collect::<Vec<_>>();
        assert_eq!(indices, [1, 0, 2]);
        assert!(observation.tiles_for_answer("甲乙甲乙丁").is_err());
    }
}
