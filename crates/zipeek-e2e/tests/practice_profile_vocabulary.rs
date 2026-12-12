use thirtyfour::prelude::*;
use zipeek_e2e::page_objects::browser;
use zipeek_e2e::{
    HarnessResult, ScenarioCase, ScenarioContext, SuiteKind,
    page_objects::{
        WebDriverActions,
        practice_setup::{ExerciseId, PracticeSetup, VocabularyPreset, profiles},
        vocabulary::{self, FAMILIAR_NOUNS},
    },
    run_cases,
};

async fn saved_profile_restores_word_set_and_launches_only_its_words(
    context: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &context.driver;
    context.viewport().responsive(1640, 900, false).await?;
    let fixture = vocabulary::create_word_set(&context, "Familiar nouns", &FAMILIAR_NOUNS).await?;
    browser::set_preference(
        driver,
        "ambient_practice_vocabulary",
        serde_json::json!(true),
    )
    .await?;
    driver.refresh().await?;
    let setup = PracticeSetup::new(&context);
    setup.choose_only(ExerciseId::Matching).await?;
    setup.configure().await?;
    setup
        .review(&VocabularyPreset::WordSet {
            reference: fixture.reference.clone(),
        })
        .await?;
    profiles::save(driver, "Nouns matching").await?;
    driver.refresh().await?;
    context.open_route("/practice").await?;
    setup.choose_only(ExerciseId::MultipleChoice).await?;
    setup.configure().await?;
    setup.review(&VocabularyPreset::Dictionary).await?;
    driver.click("[data-practice-step='path']").await?;
    profiles::load(driver, "Nouns matching").await?;
    driver
        .query(By::Css("[data-practice-vocabulary-validation]"))
        .with_text(format!("Saved Word Set: {}", fixture.reference))
        .single()
        .await?;
    let url = setup.launch_reviewed("[data-matching-board]").await?;
    assert_prompt_membership(driver, &fixture.headwords).await?;
    assert_ambient_membership(driver, &fixture.headwords).await?;
    if context.browser.supports_cdp() {
        let devtools = zipeek_e2e::ChromeDevTools::new(driver);
        for reduced in [true, false] {
            devtools.reduced_motion(reduced).await?;
            zipeek_e2e::e2e_ensure!(
                driver
                    .execute_async(
                        include_str!(
                            "../fixtures/browser_probes/platform/ambient_motion_preference.js"
                        ),
                        vec![reduced.into(), "practice".into()]
                    )
                    .await?
                    .convert::<bool>()?,
                "Practice ambient field must hide and clear its glyphs for reduced motion, then resume"
            );
        }
        assert_ambient_membership(driver, &fixture.headwords).await?;
    }
    driver.refresh().await?;
    driver.query_single("[data-matching-board]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.current_url().await?.as_str(),
        url.as_str(),
        "Reload must restore the same practice session"
    );
    assert_prompt_membership(driver, &fixture.headwords).await?;
    assert_ambient_membership(driver, &fixture.headwords).await?;
    context
        .checkpoint("profile-word-set-launch-and-reload-membership")
        .await
}

async fn assert_ambient_membership(driver: &WebDriver, allowed: &[String]) -> HarnessResult<()> {
    let selector = "[data-practice-ambient-vocabulary] [data-ambient-glyph]";
    driver.query_first(selector).await?;
    let words: Vec<String> = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/ambient_words.js"),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(!words.is_empty() && words.len() <= 16);
    for word in words {
        zipeek_e2e::e2e_ensure!(allowed.contains(&word), "Unexpected ambient word: {word}");
    }
    zipeek_e2e::e2e_ensure!(
        driver
            .execute(
                include_str!("../fixtures/browser_probes/practice/ambient_margin_geometry.js"),
                vec![]
            )
            .await?
            .convert::<bool>()?,
        "Practice ambient vocabulary must stay outside the exercise panel"
    );
    let layer = driver
        .query_single("[data-practice-ambient-vocabulary]")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(layer.attr("aria-hidden").await?.as_deref(), Some("true"));
    Ok(())
}

async fn assert_prompt_membership(driver: &WebDriver, allowed: &[String]) -> HarnessResult<()> {
    let prompts = driver
        .find_all(By::Css(
            "[data-matching-board] [role=group][aria-label=Prompts] button",
        ))
        .await?;
    zipeek_e2e::e2e_ensure!(!prompts.is_empty(), "Matching must expose playable prompts");
    for prompt in prompts {
        let label = prompt
            .attr("aria-label")
            .await?
            .ok_or("Matching prompt needs an accessible label")?;
        zipeek_e2e::e2e_ensure!(
            allowed.contains(&label),
            "Restored profile used a word outside its Word Set: {label}"
        );
    }
    Ok(())
}

async fn insufficient_word_set_is_not_silently_replaced(
    context: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &context.driver;
    let fixture = vocabulary::create_word_set(&context, "Too small", &FAMILIAR_NOUNS[..2]).await?;
    let setup = PracticeSetup::new(&context);
    setup.choose_only(ExerciseId::Matching).await?;
    setup.configure().await?;
    driver.click("[data-practice-continue]").await?;
    driver
        .query_single("[data-practice-step-panel='vocabulary']")
        .await?;
    driver.click("[data-vocabulary-personal]").await?;
    let options = driver
        .find_all(By::Css("[data-vocabulary-set] option"))
        .await?;
    let mut checked = false;
    for option in options {
        if option.value().await?.as_deref() == Some(fixture.reference.as_str()) {
            zipeek_e2e::e2e_ensure!(
                !option.is_enabled().await?,
                "Insufficient vocabulary must be visibly unavailable"
            );
            checked = true;
        }
    }
    zipeek_e2e::e2e_ensure!(checked);
    context.checkpoint("word-set-minimum-is-explicit").await
}

async fn rapid_launch_creates_one_session(context: ScenarioContext) -> HarnessResult<()> {
    let driver = &context.driver;
    let setup = PracticeSetup::new(&context);
    setup.choose_only(ExerciseId::MultipleChoice).await?;
    setup.configure().await?;
    setup.review(&VocabularyPreset::Dictionary).await?;
    let before = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/session_inventory_count.js"),
            vec![],
        )
        .await?
        .convert::<u32>()?;
    let clicked = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/rapid_launch.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(clicked, "Practice launch button must be enabled");
    driver.query_single("[data-mcq-prompt]").await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .current_url()
            .await?
            .as_str()
            .contains("#/practice/session/")
    );
    let after = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/session_inventory_count.js"),
            vec![],
        )
        .await?
        .convert::<u32>()?;
    zipeek_e2e::e2e_ensure_eq!(
        after,
        before + 1,
        "Rapid launch must persist exactly one new session"
    );
    context.checkpoint("rapid-launch-single-session").await
}

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new("rapid_launch", rapid_launch_creates_one_session),
        ScenarioCase::new(
            "profile_word_set_launch",
            saved_profile_restores_word_set_and_launches_only_its_words,
        ),
        ScenarioCase::new(
            "insufficient_word_set",
            insufficient_word_set_is_not_silently_replaced,
        ),
    ]
}

#[tokio::test]
async fn profile_vocabulary_root() -> HarnessResult<()> {
    run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn profile_vocabulary_pages() -> HarnessResult<()> {
    run_cases(SuiteKind::Pages, scenarios()).await
}
