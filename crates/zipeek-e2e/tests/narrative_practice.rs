use thirtyfour::prelude::*;
use zipeek_e2e::{
    HarnessResult, ScenarioCase, ScenarioContext, SuiteKind,
    harness::FixtureScenario,
    page_objects::{
        WebDriverActions,
        practice_setup::{ExerciseId, PracticeSetup},
    },
    run_cases,
};

async fn reading_answers_and_restores(context: ScenarioContext) -> HarnessResult<()> {
    context.use_ai_fixture(FixtureScenario::Success).await?;
    let driver = &context.driver;
    let url = PracticeSetup::new(&context)
        .launch(
            ExerciseId::ReadingComprehension,
            "[data-reading-comprehension]",
        )
        .await?;
    let check = driver
        .query_single("[data-reading-comprehension] [data-practice-primary-action]")
        .await?;
    zipeek_e2e::e2e_ensure!(!check.is_enabled().await?);
    driver
        .query(By::Css("[data-reading-comprehension] [role=radio]"))
        .with_text("学校")
        .single()
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-reading-comprehension] [data-practice-primary-action]:not([disabled])")
        .await?
        .click()
        .await?;
    driver.query_single("[data-practice-feedback]").await?;
    context
        .assert_ai_request_kind("reading-comprehension")
        .await?;
    driver.refresh().await?;
    driver.query_single("[data-practice-feedback]").await?;
    zipeek_e2e::e2e_ensure_eq!(driver.current_url().await?.as_str(), url.as_str());
    context.checkpoint("reading-grade-and-reload").await
}

async fn story_gaps_require_a_complete_answer(context: ScenarioContext) -> HarnessResult<()> {
    context.use_ai_fixture(FixtureScenario::Success).await?;
    let driver = &context.driver;
    PracticeSetup::new(&context)
        .launch(ExerciseId::StoryBuilder, "[data-story-builder]")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single("[data-story-builder] [data-practice-primary-action]")
            .await?
            .is_enabled()
            .await?
    );
    loop {
        let action = driver
            .query_single("[data-story-builder] [data-practice-primary-action]")
            .await?;
        if action.is_enabled().await? {
            break;
        }
        let options = driver
            .find_all(By::Css(
                "[data-story-builder] [role=group][aria-label='Word bank'] button:not([disabled])",
            ))
            .await?;
        let option = options
            .first()
            .ok_or("Story gaps could not be filled from the visible word bank")?;
        option.click().await?;
    }
    driver
        .query_single("[data-story-builder] [data-practice-primary-action]:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-story-builder] [data-practice-feedback]")
        .await?;
    context.assert_ai_request_kind("story-builder").await?;
    context.checkpoint("story-word-bank-and-grading").await
}

async fn conversation_reply_advances(context: ScenarioContext) -> HarnessResult<()> {
    context.use_ai_fixture(FixtureScenario::Success).await?;
    let driver = &context.driver;
    PracticeSetup::new(&context)
        .launch(
            ExerciseId::ConversationPractice,
            "[data-conversation-practice]",
        )
        .await?;
    let heading = driver
        .query(By::Css("[data-conversation-practice] p"))
        .with_text("Turn 1 of")
        .single()
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single("[data-conversation-practice] [data-practice-primary-action]")
            .await?
            .is_enabled()
            .await?
    );
    driver
        .query(By::Css("[data-conversation-practice] [role=radio]"))
        .with_text("?????")
        .single()
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-conversation-practice] [data-practice-primary-action]:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-conversation-practice] p"))
        .with_text("Turn 2 of")
        .single()
        .await?;
    driver.refresh().await?;
    let restored = driver
        .query(By::Css("[data-conversation-practice] p"))
        .with_text("Turn 1 of")
        .single()
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        restored,
        heading,
        "Reload restores the same ungraded dialogue instance"
    );
    let turns = heading
        .rsplit_once(" of ")
        .and_then(|(_, count)| count.parse::<usize>().ok())
        .filter(|count| (1..=16).contains(count))
        .ok_or("Dialogue has no bounded visible turn count")?;
    for turn in 1..=turns {
        driver
            .query(By::Css("[data-conversation-practice] p"))
            .with_text(format!("Turn {turn} of {turns}"))
            .single()
            .await?;
        driver
            .query(By::Css("[data-conversation-practice] [role=radio]"))
            .with_text("?????")
            .single()
            .await?
            .click()
            .await?;
        driver
            .query_single(
                "[data-conversation-practice] [data-practice-primary-action]:not([disabled])",
            )
            .await?
            .click()
            .await?;
    }
    driver
        .query_single("[data-practice-feedback][data-practice-feedback-verdict=correct]")
        .await?;
    context
        .assert_ai_request_kind("conversation-practice")
        .await?;
    context.checkpoint("conversation-turn-and-reload").await
}

async fn build_hanzi_placement_and_reset(context: ScenarioContext) -> HarnessResult<()> {
    let driver = &context.driver;
    PracticeSetup::new(&context)
        .launch(ExerciseId::BuildHanzi, "[data-exercise='build-hanzi']")
        .await?;
    let reset = driver.query_single("[aria-label='Reset assembly']").await?;
    zipeek_e2e::e2e_ensure!(!reset.is_enabled().await?);
    let tile = driver
        .query(By::Css("[data-build-hanzi-tile]:not([disabled])"))
        .first()
        .await?;
    tile.click().await?;
    driver
        .query_single("[aria-label='Reset assembly']:not([disabled])")
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single("[aria-label='Reset assembly']")
            .await?
            .is_enabled()
            .await?
    );
    context.checkpoint("build-hanzi-placement-reset").await
}

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new("reading_answer_restore", reading_answers_and_restores),
        ScenarioCase::new("story_gap_submission", story_gaps_require_a_complete_answer),
        ScenarioCase::new("conversation_turn_restore", conversation_reply_advances),
        ScenarioCase::new("build_hanzi_reset", build_hanzi_placement_and_reset),
    ]
}

#[tokio::test]
async fn narrative_practice_root() -> HarnessResult<()> {
    run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn narrative_practice_pages() -> HarnessResult<()> {
    run_cases(SuiteKind::Pages, scenarios()).await
}
