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

async fn complete_chat(context: ScenarioContext, count: usize, correct: bool) -> HarnessResult<()> {
    context.use_ai_fixture(FixtureScenario::Success).await?;
    let driver = &context.driver;
    let setup = PracticeSetup::new(&context);
    setup.choose_only(ExerciseId::DialogueResponse).await?;
    setup.configure().await?;
    let selector =
        format!("//fieldset[legend='Reply choices']//button[normalize-space(.)='{count}']");
    driver
        .query(By::XPath(&selector))
        .single()
        .await?
        .click()
        .await?;
    let url = setup.start("[data-dialogue-response]").await?;
    let action = "[data-dialogue-response] [data-practice-primary-action]";
    let radios = "[data-dialogue-response] [role=radio]";
    zipeek_e2e::e2e_ensure_eq!(driver.find_all(By::Css(radios)).await?.len(), count);
    zipeek_e2e::e2e_ensure!(!driver.query_single(action).await?.is_enabled().await?);
    driver
        .query_single("[data-dialogue-response] [aria-label='Play utterance']")
        .await?;
    let original = driver.find_all(By::Css(radios)).await?;
    let mut expected = Vec::new();
    for choice in original {
        expected.push(choice.text().await?);
    }
    context.assert_ai_request_kind("dialogue-response").await?;
    driver.refresh().await?;
    driver.query_single("[data-dialogue-response]").await?;
    zipeek_e2e::e2e_ensure_eq!(driver.current_url().await?.as_str(), url.as_str());
    let mut restored = Vec::new();
    for choice in driver.find_all(By::Css(radios)).await? {
        restored.push(choice.text().await?);
    }
    zipeek_e2e::e2e_ensure_eq!(
        restored,
        expected,
        "Reload must restore the same generated exchange and option order"
    );
    let answer = if correct {
        "我想喝茶。"
    } else {
        "今天下雨。"
    };
    driver
        .query(By::Css(radios))
        .with_text(answer)
        .single()
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-dialogue-response] [role=radio][aria-checked=true]")
        .await?;
    driver.query_single(action).await?.click().await?;
    let verdict = if correct { "correct" } else { "incorrect" };
    let feedback = driver
        .query_single(&format!(
            "[data-dialogue-response] [data-practice-feedback-verdict='{verdict}']"
        ))
        .await?;
    let text = feedback.text().await?;
    zipeek_e2e::e2e_ensure!(
        text.contains("我想喝茶。")
            && text.contains("I would like tea.")
            && text.contains("The question asks what to drink.")
    );
    for choice in driver.find_all(By::Css(radios)).await? {
        zipeek_e2e::e2e_ensure!(!choice.is_enabled().await?);
    }
    driver
        .query_single("[data-dialogue-response] [aria-label='Play correct reply']")
        .await?;
    context
        .checkpoint(if correct {
            "chat-correct"
        } else {
            "chat-incorrect"
        })
        .await?;
    driver
        .query_single("[data-dialogue-response] [data-practice-continue]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-dialogue-response] [data-practice-primary-action]:disabled, [data-practice-local-summary]").await?;
    context.checkpoint("chat-continue").await
}

async fn chat_two_replies(context: ScenarioContext) -> HarnessResult<()> {
    complete_chat(context, 2, true).await
}

async fn chat_three_replies(context: ScenarioContext) -> HarnessResult<()> {
    complete_chat(context, 3, false).await
}

async fn build_hanzi_placement_and_reset(context: ScenarioContext) -> HarnessResult<()> {
    let driver = &context.driver;
    let url = PracticeSetup::new(&context)
        .launch(ExerciseId::BuildHanzi, "[data-exercise='build-hanzi'][data-exercise-owner='hanzi']")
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
    driver.refresh().await?;
    driver.query_single("[data-exercise='build-hanzi'][data-exercise-owner='hanzi']").await?;
    zipeek_e2e::e2e_ensure_eq!(driver.current_url().await?.as_str(), url.as_str());
    context.checkpoint("build-hanzi-placement-reset").await
}

fn scenarios() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase::new("reading_answer_restore", reading_answers_and_restores),
        ScenarioCase::new("story_gap_submission", story_gaps_require_a_complete_answer),
        ScenarioCase::new("conversation_turn_restore", conversation_reply_advances),
        ScenarioCase::new("chat_two_replies", chat_two_replies),
        ScenarioCase::new("chat_three_replies", chat_three_replies),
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
