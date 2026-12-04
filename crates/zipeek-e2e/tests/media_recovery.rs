use zipeek_e2e::{
    AppRoute, Harness, HarnessResult, ScenarioContext, SuiteKind, e2e_ensure, e2e_ensure_eq,
    page_objects::{
        WebDriverActions, audio_probes, image_vocabulary,
        practice_setup::{ExerciseId, PracticeSetup},
        selectors::speaking,
    },
};

async fn picture_answer_locks_restores_and_regenerates(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.configure_image_exercise_fixtures().await?;
    let setup = PracticeSetup::new(&ctx);
    setup.choose_only(ExerciseId::PictureVocabulary).await?;
    setup.configure().await?;
    driver.click("[data-practice-config-tab='image']").await?;
    driver.click("[data-image-correct-count='1']").await?;
    let url = setup.start(image_vocabulary::PAGE).await?;
    image_vocabulary::ready(driver).await?;
    e2e_ensure!(
        !driver
            .element(image_vocabulary::CHECK)
            .await?
            .is_enabled()
            .await?
    );
    let choices = driver.find_all_css(image_vocabulary::ANSWERS).await?;
    e2e_ensure!([4, 9, 16].contains(&choices.len()));
    choices[0].click().await?;
    choices[1].click().await?;
    e2e_ensure_eq!(
        driver
            .find_all_css("[data-image-answer-option][aria-pressed='true']")
            .await?
            .len(),
        1,
        "Single-choice selection must replace the previous answer"
    );
    driver.click(image_vocabulary::CHECK).await?;
    let feedback = driver.query_single(image_vocabulary::VERDICT).await?;
    let verdict = feedback
        .attr("data-practice-feedback-verdict")
        .await?
        .ok_or("Image feedback has no verdict")?;
    e2e_ensure!(matches!(verdict.as_str(), "correct" | "incorrect"));
    e2e_ensure!(image_vocabulary::all_options_disabled(driver).await?);
    ctx.checkpoint("picture-graded-answer-locked").await?;
    driver.refresh().await?;
    image_vocabulary::ready(driver).await?;
    e2e_ensure_eq!(driver.current_url().await?.as_str(), url.as_str());
    e2e_ensure!(
        !driver
            .element(image_vocabulary::CHECK)
            .await?
            .is_enabled()
            .await?
    );
    image_vocabulary::regenerate(driver).await?;
    image_vocabulary::ready(driver).await?;
    e2e_ensure!(
        !driver
            .element(image_vocabulary::CHECK)
            .await?
            .is_enabled()
            .await?
    );
    ctx.checkpoint("picture-reload-regeneration-gates").await
}

async fn active_microphone_is_released_on_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let session_url = PracticeSetup::new(&ctx)
        .launch(ExerciseId::Speaking, speaking::INITIALIZED)
        .await?;
    driver.query_single(speaking::INITIALIZED).await?;
    e2e_ensure!(audio_probes::install_capture_probe(driver).await?);
    driver.click(speaking::START).await?;
    audio_probes::wait_for_recorder_phase(driver, "recording").await?;
    audio_probes::wait_for_capture_data(driver, 0).await?;
    let counts = audio_probes::capture_counts(driver).await?;
    e2e_ensure!(counts.acquired > 0 && counts.stopped < counts.acquired);
    ctx.checkpoint("microphone-active-before-navigation")
        .await?;
    ctx.navigate_in_app(AppRoute::new("/browse")?).await?;
    driver
        .query_single("[data-component='browse-page']")
        .await?;
    audio_probes::wait_for_track_release(driver).await?;
    e2e_ensure!(driver.find_all_css(speaking::RECORDER).await?.is_empty());
    let path = session_url
        .split_once('#')
        .ok_or("Session URL has no fragment")?
        .1;
    ctx.navigate_in_app(AppRoute::from_deep_link(path)?).await?;
    driver.query_single(speaking::INITIALIZED).await?;
    driver.click(speaking::START).await?;
    audio_probes::wait_for_recorder_phase(driver, "recording").await?;
    audio_probes::wait_for_capture_data(driver, counts.bytes).await?;
    driver.click(speaking::STOP).await?;
    audio_probes::wait_for_recorder_phase(driver, "ready").await?;
    let final_counts = audio_probes::wait_for_track_release(driver).await?;
    e2e_ensure_eq!(
        final_counts.requests,
        2,
        "Returning to Speaking must reacquire its own microphone"
    );
    e2e_ensure!(
        driver
            .element(speaking::PLAYBACK)
            .await?
            .attr("src")
            .await?
            .is_some_and(|url| url.starts_with("blob:"))
    );
    ctx.checkpoint("microphone-recovered-after-navigation")
        .await?;
    Ok(())
}

async fn run(kind: SuiteKind) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    harness
        .run(
            "picture-grade-reload-regenerate",
            picture_answer_locks_restores_and_regenerates,
        )
        .await?;
    harness
        .run(
            "microphone-unmount-reentry",
            active_microphone_is_released_on_navigation,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn media_recovery_at_root() -> HarnessResult<()> {
    run(SuiteKind::Root).await
}

#[tokio::test]
async fn media_recovery_at_pages_base() -> HarnessResult<()> {
    run(SuiteKind::Pages).await
}
