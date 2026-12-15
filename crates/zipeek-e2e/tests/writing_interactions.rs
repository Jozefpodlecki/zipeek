use std::time::Duration;
use zipeek_e2e::js_scripts::learning;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::page_objects::{browser, word_sets};
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::writing};

async fn writing_source_switches_are_exclusive(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    word_sets::create(driver, "Writing vocabulary").await?;
    ctx.open_route("/hanzi-studio").await?;
    driver.query_single(writing::PAGE).await?;
    driver
        .query_single("[data-vocabulary-source='sets']:not(:disabled)")
        .await?;
    let choices = driver.find_all_css(writing::SOURCES).await?;
    zipeek_e2e::e2e_ensure_eq!(
        choices.len(),
        2,
        "Writing vocabulary must have two source modes"
    );
    for index in 0..choices.len() {
        writing::select_source(driver, index).await?;
        let active = driver
            .find_all_css("[aria-label='Vocabulary source'] button[aria-pressed='true']")
            .await?;
        zipeek_e2e::e2e_ensure_eq!(
            active.len(),
            1,
            "Exactly one writing source must be selected"
        );
    }
    ctx.checkpoint("writing-vocabulary-mode").await?;
    Ok(())
}

async fn writing_search_is_available_without_word_sets(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/hanzi-studio").await?;
    driver.query_single(writing::PAGE).await?;
    driver
        .query_single("[data-vocabulary-source='search'][aria-pressed='true']")
        .await?;
    let sets = driver
        .query_single("[data-vocabulary-source='sets']")
        .await?;
    zipeek_e2e::e2e_ensure!(
        !sets.is_enabled().await?,
        "Unavailable Word Sets must not be selectable"
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("#write-hanzi-search[placeholder='Find in this set']")
            .await?
            .is_empty(),
        "No set filter should appear when the collection is absent"
    );
    let field = driver.query_single(writing::SEARCH).await?;
    zipeek_e2e::e2e_ensure!(
        field.is_displayed().await?,
        "Vocabulary search must be available with no saved Word Sets"
    );
    zipeek_e2e::e2e_ensure!(
        !field
            .attr("placeholder")
            .await?
            .unwrap_or_default()
            .is_empty()
    );
    field.send_keys("hello").await?;
    zipeek_e2e::e2e_ensure_eq!(
        field.prop("value").await?.as_deref(),
        Some("hello"),
        "Vocabulary search must accept input without a saved Word Set"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.find_all_css(writing::ACTIVE_SOURCE).await?.len(),
        1,
        "Searching must not change the selected vocabulary source"
    );
    driver
        .query_single("[aria-label='Paste from clipboard']")
        .await?;
    driver.click("[aria-label='Clear search']").await?;
    zipeek_e2e::e2e_ensure!(browser::focused_element_has_id(driver, "write-hanzi-search").await?);
    zipeek_e2e::e2e_ensure_eq!(field.prop("value").await?.as_deref(), Some(""));
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[aria-label='Clear search']")
            .await?
            .is_empty()
    );
    Ok(())
}

async fn writing_pinyin_sequence_ranking(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/hanzi-studio").await?;
    driver.query_single(writing::PAGE).await?;
    driver.click("[data-vocabulary-source='search']").await?;
    driver.query_single(writing::SEARCH).await?.send_keys("biao3ge1").await?;
    let result = driver.query_wait_first(
        "#write-hanzi-suggestions button[data-word-id]",
        Duration::from_secs(30),
        Duration::from_millis(100),
    ).await?;
    zipeek_e2e::e2e_ensure!(result.text().await?.starts_with("表哥"), "Studio must preserve complete-reading rank from the dictionary");
    ctx.checkpoint("writing-pinyin-sequence-ranking").await?;
    Ok(())
}

async fn standalone_replay_preserves_progress(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/hanzi-studio").await?;
    driver
        .query_single(writing::SEARCH)
        .await?
        .send_keys("你好")
        .await?;
    driver
        .query_wait_first(
            "#write-hanzi-suggestions button[data-word-id]",
            Duration::from_secs(15),
            Duration::from_millis(100),
        )
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(writing::assessment_phase(driver).await?, "ready");
    let selector = "[data-hanzi-training-progress] [role='progressbar']";
    let bar = driver.query_single(selector).await?;
    let before = bar.attr("aria-valuenow").await?;
    let maximum = bar.attr("aria-valuemax").await?;
    zipeek_e2e::e2e_ensure!(before.is_some());
    zipeek_e2e::e2e_ensure!(maximum.is_some());
    driver.click(writing::HANZI_REPLAY).await?;
    driver.query_single("[data-hanzi-replay]").await?;
    let during = driver.query_single(selector).await?;
    zipeek_e2e::e2e_ensure_eq!(during.attr("aria-valuenow").await?, before.clone());
    zipeek_e2e::e2e_ensure_eq!(during.attr("aria-valuemax").await?, maximum.clone());
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-hanzi-training-progress] [data-stroke-state='replay']")
            .await?
            .is_empty(),
        "Demonstration must never replace assessed stroke segments"
    );
    writing::wait_for_replay_to_finish(driver).await?;
    let after = driver.query_single(selector).await?;
    zipeek_e2e::e2e_ensure_eq!(after.attr("aria-valuenow").await?, before);
    zipeek_e2e::e2e_ensure_eq!(after.attr("aria-valuemax").await?, maximum);
    ctx.checkpoint("standalone-writing-stable-progress").await?;
    Ok(())
}

async fn writing_layout_uses_responsive_tailwind(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    driver.set_window_rect(0, 0, 1280, 800).await?;
    ctx.open_route("/hanzi-studio").await?;
    driver.query_single(writing::PAGE).await?;
    driver
        .query_single("[data-vocabulary-source='search']")
        .await?
        .click()
        .await?;
    driver.query_single(writing::SEARCH).await?.send_keys("你好").await?;
    let result_selector = "#write-hanzi-suggestions button[data-word-id]";
    driver
        .query_wait_first(result_selector, Duration::from_secs(20), Duration::from_millis(100))
        .await?;
    let desktop = driver
        .execute(learning::WRITING_TAILWIND_DESKTOP_LAYOUT, vec![])
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(desktop, "Expanded studio must contain both panels without overflow");

    let mobile_size = ctx.viewport().responsive(390, 844, true).await?;
    let mobile_result: HarnessResult<()> = async {
        let width = driver
            .execute(learning::WRITING_VIEWPORT_WIDTH, vec![])
            .await?
            .convert::<u64>()?;
        zipeek_e2e::e2e_ensure_eq!(width, u64::from(mobile_size.width));
        let mobile = driver
            .execute(learning::WRITING_TAILWIND_MOBILE_LAYOUT, vec![])
            .await?
            .convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(mobile, "Compact studio must stack without overflow");
        driver.query_first(result_selector).await?.click().await?;
        driver.query_single("[data-vocabulary-open='false']").await?;
        let picker = driver.query_single("#studio-word-picker").await?;
        zipeek_e2e::e2e_ensure!(!picker.is_displayed().await?, "Word selection must collapse the compact picker");
        driver.query_single(writing::HANZI_CANVAS).await?;
        let character = driver.query_single(writing::HANZI_CANVAS).await?.attr("data-hanzi-character").await?;
        driver.click("button[aria-label='Choose another word']").await?;
        driver.query_single("[data-vocabulary-open='true']").await?;
        zipeek_e2e::e2e_ensure!(picker.is_displayed().await?);
        driver.click("button[aria-label='Hide word picker']").await?;
        driver.query_single("[data-vocabulary-open='false']").await?;
        zipeek_e2e::e2e_ensure_eq!(driver.query_single(writing::HANZI_CANVAS).await?.attr("data-hanzi-character").await?, character.clone());
        let mobile = driver.execute(learning::WRITING_TAILWIND_MOBILE_LAYOUT, vec![]).await?.convert::<bool>()?;
        zipeek_e2e::e2e_ensure!(mobile, "Selected compact studio must contain its canvas");
        ctx.checkpoint("hanzi-studio-compact-writing").await?;

        ctx.viewport().viewport(1280, 1000, false).await?;
        zipeek_e2e::e2e_ensure!(picker.is_displayed().await?, "Expanded studio must show the picker regardless of its compact disclosure state");
        zipeek_e2e::e2e_ensure_eq!(driver.query_single(writing::HANZI_CANVAS).await?.attr("data-hanzi-character").await?, character);
        driver.click("[data-studio-select='recognize']").await?;
        driver.query_single("[data-component='hanzi-studio'][data-studio-mode='recognize']").await?;
        driver.query_single("[data-recognition-canvas]").await?;
        zipeek_e2e::e2e_ensure!(driver.find_all_css(writing::PAGE).await?.is_empty(), "Inactive writing workspace must be unmounted");
        driver.click("[data-studio-select='write']").await?;
        driver.query_single("[data-component='hanzi-studio'][data-studio-mode='write']").await?;
        zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-recognition-canvas]").await?.is_empty(), "Inactive recognition workspace must be unmounted");
        ctx.checkpoint("hanzi-studio-mode-navigation").await?;
        Ok(())
    }
    .await;
    ctx.viewport().viewport(1280, 1000, false).await?;
    mobile_result
}

async fn select_studio_word(ctx: &ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/hanzi-studio").await?;
    driver.query_single(writing::SEARCH).await?.send_keys("你好").await?;
    driver
        .query_wait_first(
            "#write-hanzi-suggestions button[data-word-id]",
            Duration::from_secs(15),
            Duration::from_millis(100),
        )
        .await?
        .click()
        .await?;
    driver.query_single(writing::HANZI_TRAINING).await?;
    Ok(())
}

async fn hanzi_training_never_accepts_without_reference(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    select_studio_word(&ctx).await?;
    driver.query_single(writing::HANZI_TRAINING).await?;
    let assessment = driver
        .query_wait_first(
            writing::HANZI_ASSESSMENT_RESOLVED,
            Duration::from_secs(15),
            Duration::from_millis(200),
        )
        .await?;
    let phase = assessment
        .attr("data-hanzi-assessment")
        .await?
        .unwrap_or_default();
    match phase.as_str() {
        "ready" => {
            zipeek_e2e::e2e_ensure!(
                driver.is_present(writing::HANZI_NEXT_STROKE).await?,
                "Available training references must display the next start point"
            );
            driver.query_single("[data-hanzi-training-progress] [role='progressbar']").await?;
        }
        "unavailable" => {
            zipeek_e2e::e2e_ensure!(
                driver.is_present(writing::HANZI_RETRY).await?,
                "Missing stroke references must offer retry"
            );
            driver.click(writing::HANZI_CANVAS).await?;
            zipeek_e2e::e2e_ensure_eq!(
                driver
                    .query_single(writing::HANZI_TRAINING)
                    .await?
                    .attr("data-hanzi-strokes-completed")
                    .await?
                    .as_deref(),
                Some("0"),
                "Missing references may not advance stroke progress"
            );
        }
        other => return Err(format!("Unexpected writing phase: {other}").into()),
    }
    ctx.checkpoint("hanzi-training-reference-state").await?;
    Ok(())
}

async fn hanzi_guide_toggle_and_character_switch(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    select_studio_word(&ctx).await?;
    driver.query_single(writing::HANZI_TRAINING).await?;
    let canvas = driver.query_single(writing::HANZI_CANVAS).await?;
    let original = canvas
        .attr("data-hanzi-character")
        .await?
        .unwrap_or_default();
    zipeek_e2e::e2e_ensure_eq!(writing::assessment_phase(driver).await?, "ready");
    let toggle = driver.query_single(writing::HANZI_GUIDE_TOGGLE).await?;
    zipeek_e2e::e2e_ensure_eq!(toggle.attr("aria-pressed").await?.as_deref(), Some("true"));
    toggle.click().await?;
    zipeek_e2e::e2e_ensure_eq!(toggle.attr("aria-pressed").await?.as_deref(), Some("false"));
    zipeek_e2e::e2e_ensure!(
        !driver.is_present(writing::HANZI_GUIDE).await?,
        "Guide must be hidden after toggling it off"
    );
    toggle.click().await?;
    zipeek_e2e::e2e_ensure_eq!(toggle.attr("aria-pressed").await?.as_deref(), Some("true"));
    let targets = driver.find_all_css(writing::HANZI_CHARACTER_CHOICE).await?;
    zipeek_e2e::e2e_ensure!(
        targets.len() >= 2,
        "Need at least two selectable Hanzi targets"
    );
    targets[1].click().await?;
    let selected = driver
        .query_single(writing::HANZI_CANVAS)
        .await?
        .attr("data-hanzi-character")
        .await?
        .unwrap_or_default();
    zipeek_e2e::e2e_ensure!(
        selected != original,
        "Target switch must replace canvas character"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-completed")
            .await?
            .as_deref(),
        Some("0"),
        "Switching targets must reset completed strokes"
    );
    ctx.checkpoint("hanzi-guide-and-target-switch").await?;
    Ok(())
}

async fn hanzi_rejection_and_reset(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    select_studio_word(&ctx).await?;
    let assessment = driver
        .query_wait_first(
            writing::HANZI_ASSESSMENT_RESOLVED,
            Duration::from_secs(15),
            Duration::from_millis(200),
        )
        .await?;
    let phase = assessment
        .attr("data-hanzi-assessment")
        .await?
        .unwrap_or_default();
    if phase == "unavailable" {
        zipeek_e2e::e2e_ensure!(
            !driver.is_present(writing::HANZI_FEEDBACK).await?,
            "No grading feedback may appear without reference data"
        );
        zipeek_e2e::e2e_ensure!(
            driver.is_present(writing::HANZI_RETRY).await?,
            "Failed references must offer retry"
        );
        driver
            .query_single(writing::HANZI_RETRY)
            .await?
            .click()
            .await?;
        zipeek_e2e::e2e_ensure_eq!(
            driver
                .query_single(writing::HANZI_TRAINING)
                .await?
                .attr("data-hanzi-strokes-completed")
                .await?
                .as_deref(),
            Some("0"),
            "Retry may not advance progress"
        );
        return Ok(());
    }
    zipeek_e2e::e2e_ensure_eq!(phase.as_str(), "ready");
    driver
        .query_single(writing::HANZI_REPLAY)
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver.is_present("[data-hanzi-replay]").await?,
        "Replay should expose stroke animation"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.query_single(writing::HANZI_TRAINING).await?
            .attr("data-hanzi-strokes-completed").await?.as_deref(),
        Some("0"),
        "Replay cannot advance learner progress"
    );

    let canvas = driver.query_single(writing::HANZI_CANVAS).await?;
    driver
        .action_chain()
        .move_to_element_center(&canvas)
        .click()
        .perform()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver.is_present("[data-hanzi-replay]").await?,
        "Drawing should cancel replay"
    );
    let feedback = driver
        .query_wait_first(
            writing::HANZI_FEEDBACK,
            Duration::from_secs(5),
            Duration::from_millis(100),
        )
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        feedback.attr("data-hanzi-feedback").await?.as_deref(),
        Some("rejected")
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-completed")
            .await?
            .as_deref(),
        Some("0"),
        "Rejected stroke cannot advance progress"
    );
    driver
        .query_single(writing::HANZI_RESET)
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver.is_present(writing::HANZI_FEEDBACK).await?,
        "Clearing must reset visible grading feedback"
    );
    ctx.checkpoint("hanzi-reject-and-clear").await?;
    Ok(())
}

async fn hanzi_replay_restores_practice_progress(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    select_studio_word(&ctx).await?;
    driver.query_single(writing::HANZI_TRAINING).await?;
    let phase = writing::assessment_phase(driver).await?;
    if phase == "unavailable" {
        zipeek_e2e::e2e_ensure!(
            driver.is_present(writing::HANZI_RETRY).await?,
            "An unavailable reference must provide recovery rather than replay"
        );
        return Ok(());
    }
    zipeek_e2e::e2e_ensure_eq!(phase, "ready", "Unexpected reference readiness state");
    let progress_before = driver
        .query_single(writing::HANZI_TRAINING)
        .await?
        .attr("data-hanzi-strokes-completed")
        .await?
        .unwrap_or_default();
    driver
        .query_single(writing::HANZI_REPLAY)
        .await?
        .click()
        .await?;
    let replay = driver.query_single("[data-hanzi-replay]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        replay.attr("data-replay-start").await?.as_deref(),
        Some(progress_before.as_str()),
        "Replay starts at the next unresolved stroke"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.query_single(writing::HANZI_TRAINING).await?
            .attr("data-hanzi-strokes-completed").await?.as_deref(),
        Some(progress_before.as_str())
    );
    writing::wait_for_replay_to_finish(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-completed")
            .await?
            .unwrap_or_default(),
        progress_before,
        "Watching strokes must not change accepted practice strokes"
    );
    driver
        .query_single(writing::HANZI_REPLAY)
        .await?
        .click()
        .await?;
    driver.query_single("[data-hanzi-replay]").await?;
    driver
        .query_single(writing::HANZI_RESET)
        .await?
        .click()
        .await?;
    zipeek_e2e::e2e_ensure!(
        !driver.is_present("[data-hanzi-replay]").await?,
        "Clear must cancel replay without waiting for the animation timer"
    );
    ctx.checkpoint("hanzi-replay-completes-and-cancels").await?;
    Ok(())
}

async fn write_hanzi_is_selectable_as_practice_exercise(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='advanced']").await?;
    let tile = driver
        .query_single("[data-practice-exercise='write-hanzi']")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(tile.attr("aria-pressed").await?.as_deref(), Some("false"));
    tile.click().await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-exercise='write-hanzi']")
            .await?
            .attr("aria-pressed")
            .await?
            .as_deref(),
        Some("true"),
        "Write Hanzi must participate in the shared Practice exercise selector"
    );
    ctx.checkpoint("write-hanzi-practice-selection").await?;
    Ok(())
}

async fn hosted_writing_fits_viewport(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.viewport().responsive(1280, 800, false).await?;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='quick']").await?;
    let tile = driver
        .query_single("[data-practice-exercise='write-hanzi']")
        .await?;
    if tile.attr("aria-pressed").await?.as_deref() != Some("true") {
        tile.click().await?;
    }
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    let canvas = driver
        .query_single("[data-writing-practice-workspace] [data-hanzi-canvas]")
        .await?;
    let character = canvas
        .attr("data-hanzi-character")
        .await?
        .unwrap_or_default();
    zipeek_e2e::e2e_ensure!(
        !character.is_empty()
            && !"一二三十八人入了又刀力卜上下心不大小口工土士干千丁七九山"
                .contains(character.as_str()),
        "Default writing policy excludes trivial characters"
    );
    let strokes = driver
        .query_single(writing::HANZI_TRAINING)
        .await?
        .attr("data-hanzi-strokes-completed")
        .await?;
    let desktop = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/writing_compact_viewport.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        desktop,
        "Hosted writing must fit its canvas and controls beside the word reference"
    );
    ctx.viewport().responsive(1280, 650, false).await?;
    let compact = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/writing_compact_viewport.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        compact,
        "Hosted writing must remain bounded in a shorter desktop viewport"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-writing-practice-workspace] [data-hanzi-canvas]")
            .await?
            .attr("data-hanzi-character")
            .await?
            .as_deref(),
        Some(character.as_str()),
        "Resize must preserve the active target"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-completed")
            .await?,
        strokes,
        "Resize must preserve completed strokes"
    );
    ctx.checkpoint("hosted-writing-compact-viewport").await?;
    Ok(())
}

async fn hosted_remaining_strokes_preserve_prefix(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='advanced']").await?;
    for tile in driver.find_all_css("[data-practice-exercise]").await? {
        let target = tile.attr("data-practice-exercise").await?.as_deref() == Some("write-hanzi");
        let selected = tile.attr("aria-pressed").await?.as_deref() == Some("true");
        if target != selected {
            tile.click().await?;
        }
    }
    driver
        .click("[data-practice-exercise-stage='configure']")
        .await?;
    driver.click("[data-writing-mode='remaining']").await?;
    driver.click("[data-writing-prefill='half']").await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(writing::assessment_phase(driver).await?, "ready");
    let board = driver.query_single(writing::HANZI_TRAINING).await?;
    let total: usize = board
        .attr("data-hanzi-strokes-total")
        .await?
        .unwrap_or_default()
        .parse()
        .map_err(|error| format!("Invalid total stroke count: {error}"))?;
    let prefix = if total < 2 {
        0
    } else {
        (total / 2).clamp(1, total - 1)
    };
    zipeek_e2e::e2e_ensure_eq!(
        board.attr("data-hanzi-strokes-prefilled").await?.as_deref(),
        Some(prefix.to_string().as_str())
    );
    zipeek_e2e::e2e_ensure_eq!(
        board.attr("data-hanzi-strokes-completed").await?.as_deref(),
        Some(prefix.to_string().as_str())
    );
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single(writing::HANZI_UNDO)
            .await?
            .is_enabled()
            .await?
    );
    driver.click(writing::HANZI_REPLAY).await?;
    let replay = driver.query_single("[data-hanzi-replay]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        replay.attr("data-replay-start").await?.as_deref(),
        Some(prefix.to_string().as_str())
    );
    writing::wait_for_replay_to_finish(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-completed")
            .await?
            .as_deref(),
        Some(prefix.to_string().as_str())
    );
    driver.query_single("[data-exercise='write-hanzi'][data-exercise-owner='hanzi']").await?;
    driver.refresh().await?;
    driver.query_single("[data-exercise='write-hanzi'][data-exercise-owner='hanzi']").await?;
    zipeek_e2e::e2e_ensure_eq!(writing::assessment_phase(driver).await?, "ready");
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single(writing::HANZI_TRAINING)
            .await?
            .attr("data-hanzi-strokes-prefilled")
            .await?
            .as_deref(),
        Some(prefix.to_string().as_str())
    );
    ctx.checkpoint("hosted-writing-remaining-prefix").await?;
    Ok(())
}

#[tokio::test]
async fn writing_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "writing-source-selection",
            writing_source_switches_are_exclusive,
        )
        .await?;
    harness
        .run(
            "writing-search-without-word-sets",
            writing_search_is_available_without_word_sets,
        )
        .await?;
    harness
        .run("writing-pinyin-sequence-ranking", writing_pinyin_sequence_ranking)
        .await?;
    harness
        .run(
            "standalone-writing-stable-progress",
            standalone_replay_preserves_progress,
        )
        .await?;
    harness
        .run(
            "writing-tailwind-responsive-layout",
            writing_layout_uses_responsive_tailwind,
        )
        .await?;
    harness
        .run(
            "hanzi-training-reference-state",
            hanzi_training_never_accepts_without_reference,
        )
        .await?;
    harness
        .run(
            "hanzi-guide-and-target-switch",
            hanzi_guide_toggle_and_character_switch,
        )
        .await?;
    harness
        .run("hanzi-reject-and-clear", hanzi_rejection_and_reset)
        .await?;
    harness
        .run(
            "hanzi-replay-completes-and-cancels",
            hanzi_replay_restores_practice_progress,
        )
        .await?;
    harness
        .run(
            "write-hanzi-practice-selection",
            write_hanzi_is_selectable_as_practice_exercise,
        )
        .await?;
    harness
        .run(
            "hosted-writing-compact-viewport",
            hosted_writing_fits_viewport,
        )
        .await?;
    harness
        .run(
            "hosted-writing-remaining-prefix",
            hosted_remaining_strokes_preserve_prefix,
        )
        .await?;
    harness.finish().await
}
