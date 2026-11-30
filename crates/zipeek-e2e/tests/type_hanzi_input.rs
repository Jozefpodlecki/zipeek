use thirtyfour::prelude::*;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    js_scripts::chinese_input,
    page_objects::{WebDriverActions, session, type_exercise as typing},
};

async fn native_typing_correction_and_round_reset(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let expected = typing::launch(&ctx, false).await?;
    let position = session::current_position(driver).await?;
    let input = driver.query_single(typing::INPUT).await?;
    input.click().await?;
    typing::has_focus(driver, typing::INPUT).await?;
    input.send_keys(format!("{expected}错")).await?;
    input.send_keys(Key::Backspace).await?;
    typing::wait_value(driver, &expected).await?;
    driver
        .query_single(&format!("{}:not(:disabled)", typing::CHECK))
        .await?;
    typing::editing(driver, position).await?;
    input.send_keys(Key::Tab).await?;
    typing::has_focus(driver, typing::CHECK).await?;
    driver
        .action_chain()
        .key_down(Key::Shift)
        .send_keys(Key::Tab)
        .key_up(Key::Shift)
        .perform()
        .await?;
    typing::has_focus(driver, typing::INPUT).await?;
    ctx.checkpoint("hanzi-keyboard-editing-and-focus").await?;
    input.send_keys(Key::Enter).await?;
    ctx.checkpoint_visible("hanzi-answer-graded", typing::FEEDBACK)
        .await?;
    typing::review_and_advance(driver, position, 1, 0).await?;
    ctx.checkpoint("hanzi-next-round-clears-controlled-input")
        .await
}

async fn browser_composition_does_not_submit_candidate_enter(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let expected = typing::launch(&ctx, false).await?;
    let position = session::current_position(driver).await?;
    let input = driver.query_single(typing::INPUT).await?;
    input.click().await?;
    typing::compose(driver, "ni").await?;
    driver
        .query_single(&format!("{}[data-state='composing']", typing::WIDGET))
        .await?;
    driver
        .query_single(&format!("{}:disabled", typing::CHECK))
        .await?;
    input.send_keys(Key::Enter).await?;
    typing::editing(driver, position).await?;
    ctx.checkpoint("hanzi-ime-enter-does-not-grade-provisional-text")
        .await?;
    typing::commit_composition(driver, &expected).await?;
    driver
        .query_single(&format!("{}[data-state='ready']", typing::WIDGET))
        .await?;
    typing::wait_value(driver, &expected).await?;
    driver
        .query_single(&format!("{}:not(:disabled)", typing::CHECK))
        .await?;
    typing::editing(driver, position).await?;
    input.send_keys(Key::Enter).await?;
    typing::review_and_advance(driver, position, 1, 0).await?;
    ctx.checkpoint("hanzi-browser-composition-commits-once")
        .await
}

async fn synchronous_composition_and_legacy_enter_guards(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let expected = typing::launch(&ctx, false).await?;
    let position = session::current_position(driver).await?;
    let input = driver.query_single(typing::INPUT).await?;
    input.click().await?;
    let allowed = driver
        .execute(
            chinese_input::START_SYNCHRONOUS_COMPOSITION,
            vec![typing::INPUT.into()],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(
        allowed,
        "The widget must leave IME candidate Enter to the browser"
    );
    driver
        .query_single(&format!("{}[data-state='composing']", typing::WIDGET))
        .await?;
    typing::editing(driver, position).await?;
    let guards = driver
        .execute(
            chinese_input::COMMIT_AND_TEST_KEYBOARD_GUARDS,
            vec![typing::INPUT.into(), expected.clone().into()],
        )
        .await?
        .convert::<Vec<bool>>()?;
    e2e_ensure_eq!(guards, vec![true, true]);
    driver
        .query_single(&format!("{}[data-state='ready']", typing::WIDGET))
        .await?;
    typing::wait_value(driver, &expected).await?;
    typing::editing(driver, position).await?;
    input.send_keys(Key::Enter).await?;
    typing::review_and_advance(driver, position, 1, 0).await?;
    ctx.checkpoint("hanzi-same-turn-and-keycode-229-guards")
        .await
}

async fn paste_retry_and_reload_reset(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let expected = typing::launch(&ctx, true).await?;
    let position = session::current_position(driver).await?;
    let input = driver.query_single(typing::INPUT).await?;
    input.send_keys("未提交的草稿").await?;
    driver.refresh().await?;
    let input = driver.query_single(typing::INPUT).await?;
    typing::wait_value(driver, "").await?;
    e2e_ensure_eq!(
        input.attr("placeholder").await?.as_deref(),
        Some(expected.as_str())
    );
    typing::editing(driver, position).await?;
    input.send_keys("这不是正确答案").await?;
    input.send_keys(Key::Enter).await?;
    driver
        .query_single("[data-exercise='type'] [data-practice-retry-notice]")
        .await?;
    typing::wait_value(driver, "").await?;
    driver
        .query_single(&format!("{}:disabled", typing::CHECK))
        .await?;
    typing::editing(driver, position).await?;
    input.click().await?;
    typing::has_focus(driver, typing::INPUT).await?;
    let pasted = driver
        .execute(
            chinese_input::INSERT_FROM_PASTE,
            vec![typing::INPUT.into(), expected.clone().into()],
        )
        .await?
        .convert::<bool>()?;
    e2e_ensure!(
        pasted,
        "The Hanzi paste input event must reach the editable control"
    );
    typing::wait_value(driver, &expected).await?;
    driver
        .query_single(&format!("{}:not(:disabled)", typing::CHECK))
        .await?;
    typing::editing(driver, position).await?;
    ctx.checkpoint("hanzi-paste-after-wrong-answer-reset")
        .await?;
    driver.click(typing::CHECK).await?;
    typing::review_and_advance(driver, position, 2, 1).await?;
    ctx.checkpoint("hanzi-retry-retains-attempt-and-mistake-evidence")
        .await
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run(
            "type-hanzi-native-typing-focus-reset",
            native_typing_correction_and_round_reset,
        )
        .await?;
    harness
        .run(
            "type-hanzi-browser-composition",
            browser_composition_does_not_submit_candidate_enter,
        )
        .await?;
    harness
        .run(
            "type-hanzi-synchronous-ime-guards",
            synchronous_composition_and_legacy_enter_guards,
        )
        .await?;
    harness
        .run(
            "type-hanzi-paste-retry-reload",
            paste_retry_and_reload_reset,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn type_hanzi_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn type_hanzi_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
