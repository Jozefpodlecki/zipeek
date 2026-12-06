use thirtyfour::prelude::*;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind};

#[derive(Clone, Copy)]
enum Exercise {
    FillBlank,
    Dictation,
    SentenceBuilder,
    Transformation,
    SpotMistake,
}

impl Exercise {
    fn id(self) -> &'static str {
        match self {
            Self::FillBlank => "fill-blank",
            Self::Dictation => "audio-dictation",
            Self::SentenceBuilder => "sentence-builder",
            Self::Transformation => "sentence-transformation",
            Self::SpotMistake => "spot-mistake",
        }
    }
}

async fn launch(ctx: &ScenarioContext, exercise: Exercise) -> HarnessResult<usize> {
    let driver = &ctx.driver;
    ctx.open_route("/practice").await?;
    if matches!(exercise, Exercise::Transformation) {
        ctx.configure_ai_fixture("success").await?;
        let endpoint = serde_json::to_string(&ctx.ai_url).map_err(|error| error.to_string())?;
        let configure = format!(
            "const settings=JSON.parse(localStorage.getItem('zipeek.preferences.v1')||'{{}}');settings.ai_url={endpoint};settings.ai_model='fixture-model';localStorage.setItem('zipeek.preferences.v1',JSON.stringify(settings));"
        );
        driver.execute(&configure, vec![]).await?;
        driver.refresh().await?;
    }
    driver.click("[data-practice-path='advanced']").await?;
    for tile in driver.find_all_css("[data-practice-exercise]").await? {
        let is_target =
            tile.attr("data-practice-exercise").await?.as_deref() == Some(exercise.id());
        let is_selected = tile.attr("aria-pressed").await?.as_deref() == Some("true");
        if is_target != is_selected {
            tile.click().await?;
        }
    }
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .find_all_css("[data-practice-exercise][aria-pressed='true']")
            .await?
            .len(),
        1,
        "A completion journey must contain exactly one exercise type"
    );
    driver
        .click("[data-practice-exercise-stage='configure']")
        .await?;
    if exercise.id() == "sentence-transformation" {
        driver
            .query_single("[data-transformation-pattern-search]")
            .await?
            .send_keys("Basic 把 sentence")
            .await?;
        driver
            .query_single(
                "#grammar-pattern-results[data-open='true'] [data-grammar-pattern-id='104']",
            )
            .await?
            .click()
            .await?;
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
    driver
        .query_single("[data-component='practice-session-shell']")
        .await?;
    zipeek_e2e::e2e_ensure!(driver.find_all_css("[data-component='navigation-drawer'], [data-app-footer], [data-component='shell-header']").await?.is_empty(),
        "Practice sessions must run without the application navigation or footer");
    let progress = driver
        .query_single("[data-practice-step-progress]")
        .await?
        .text()
        .await?;
    let count = progress
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .find_map(|words| {
            (words[0] == "of")
                .then(|| words[1].parse::<usize>().ok())
                .flatten()
        })
        .ok_or_else(|| format!("Missing bounded exercise count in {progress:?}"))?;
    zipeek_e2e::e2e_ensure!(
        (1..=50).contains(&count),
        "Unexpected exercise count: {count}"
    );
    Ok(count)
}

async fn add_tiles(driver: &WebDriver, root: &str, words: &[&str]) -> HarnessResult<()> {
    for word in words {
        driver
            .click(&format!(
                "{root} button[aria-label='Add {word}']:not([disabled])"
            ))
            .await?;
    }
    Ok(())
}

async fn grade_cloze(driver: &WebDriver) -> HarnessResult<()> {
    let prompt = driver
        .query_single("[data-practice-authored-exercise]")
        .await?
        .text()
        .await?;
    let word = if prompt.contains("I bought a book yesterday") {
        "買"
    } else if prompt.contains("I study Chinese every day") {
        "學習"
    } else if prompt.contains("This cup of tea is too hot") {
        "熱"
    } else {
        return Err(format!("Unknown cloze prompt: {prompt}").into());
    };
    driver
        .query_single("#authored-hanzi-response")
        .await?
        .send_keys(word)
        .await?;
    driver
        .click("[data-practice-authored-exercise] button[type='submit']:not([disabled])")
        .await?;
    driver
        .query_with_text(
            "[data-practice-authored-exercise] [data-practice-feedback]",
            "Correct",
        )
        .await?;
    Ok(())
}

async fn answer(driver: &WebDriver, exercise: Exercise) -> HarnessResult<()> {
    match exercise {
        Exercise::FillBlank => {
            grade_cloze(driver).await?;
            driver
                .click("[data-practice-authored-exercise] [data-practice-feedback] button")
                .await?;
        }
        Exercise::Dictation => {
            zipeek_e2e::e2e_ensure!(
                driver
                    .query_single("[data-practice-authored-exercise]")
                    .await?
                    .text()
                    .await?
                    .contains("No transcript is shown until you check"),
                "Dictation must not expose the answer before grading"
            );
            driver
                .query_single("#authored-hanzi-response")
                .await?
                .send_keys("not-a-mandarin-transcript")
                .await?;
            zipeek_e2e::e2e_ensure!(
                !driver
                    .query_single("[data-practice-authored-exercise] button[type='submit']")
                    .await?
                    .is_enabled()
                    .await?,
                "Each dictation round must require fresh playback"
            );
            driver.query(By::XPath("//*[@data-practice-authored-exercise]//button[@aria-label='Play Mandarin audio']"))
                .single().await?.click().await?;
            driver
                .click("[data-practice-authored-exercise] button[type='submit']:not([disabled])")
                .await?;
            driver
                .query_with_text(
                    "[data-practice-authored-exercise] [data-practice-feedback]",
                    "Not quite",
                )
                .await?;
            driver
                .click("[data-practice-authored-exercise] [data-practice-feedback] button")
                .await?;
        }
        Exercise::SentenceBuilder => {
            zipeek_e2e::page_objects::sentence_builder::choose_correct(driver).await?;
            driver
                .click("[data-sentence-builder-check]:not([disabled])")
                .await?;
            driver
                .query_with_text(
                    "[data-practice-sentence-builder] [data-practice-feedback]",
                    "Correct",
                )
                .await?;
            driver
                .click("[data-practice-continue][data-exercise-kind=\"sentence-builder\"]")
                .await?;
        }
        Exercise::Transformation => {
            let pattern = driver
                .query_single("[data-practice-sentence-transformation]")
                .await?
                .attr("data-transformation-pattern")
                .await?
                .ok_or("Missing transformation pattern")?;
            let count = if pattern == "把" || pattern == "Basic 把 sentence" {
                5
            } else {
                6
            };
            for id in 0..count {
                driver
                    .click(&format!(
                        "[data-transformation-bank-tile='{id}']:not([disabled])"
                    ))
                    .await?;
            }
            driver
                .click("[data-sentence-transformation-check]:not([disabled])")
                .await?;
            driver
                .query_with_text(
                    "[data-practice-sentence-transformation] [data-practice-feedback]",
                    "Correct",
                )
                .await?;
            driver
                .click("[data-practice-continue][data-exercise-kind=\"sentence-transformation\"]")
                .await?;
        }
        Exercise::SpotMistake => {
            let prompt = driver
                .query_single("[data-practice-spot-mistake]")
                .await?
                .text()
                .await?;
            let (wrong_index, replacement) = if prompt.contains("I will go to school tomorrow") {
                (2, "会去")
            } else if prompt.contains("I have three books") {
                (3, "书")
            } else if prompt.contains("She drinks tea every day") {
                (3, "茶")
            } else {
                return Err(format!("Unknown Spot the Mistake prompt: {prompt}").into());
            };
            let choices = driver
                .find_all_css("[aria-label='Select the incorrect Chinese phrase'] button")
                .await?;
            choices
                .get(wrong_index)
                .ok_or("Missing incorrect phrase choice")?
                .click()
                .await?;
            driver
                .query_single("#spot-mistake-repair")
                .await?
                .send_keys(replacement)
                .await?;
            driver
                .click("[data-spot-mistake-check]:not([disabled])")
                .await?;
            let review = driver
                .query_single("[data-practice-spot-mistake] [data-practice-feedback]")
                .await?
                .text()
                .await?;
            zipeek_e2e::e2e_ensure!(
                review.contains("Mistake identified correctly")
                    && review.contains("Correction accepted"),
                "Both detection and repair must be graded independently: {review}"
            );
            driver
                .click("[data-practice-continue][data-exercise-kind=\"spot-mistake\"]")
                .await?;
        }
    }
    Ok(())
}

async fn complete(ctx: ScenarioContext, exercise: Exercise) -> HarnessResult<()> {
    let driver = &ctx.driver;
    let total = launch(&ctx, exercise).await?;
    let url = driver.current_url().await?;
    for index in 1..=total {
        driver
            .query_with_text(
                "[data-practice-step-progress]",
                &format!("Exercise {index} of {total}"),
            )
            .await?;
        answer(driver, exercise).await?;
    }
    let summary = driver.query_single("[data-practice-local-summary]").await?;
    zipeek_e2e::e2e_ensure_eq!(
        summary.attr("aria-label").await?.as_deref(),
        Some("Practice complete")
    );
    zipeek_e2e::e2e_ensure!(!summary.text().await?.contains("Practice complete!"));
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-completion-count]")
            .await?
            .text()
            .await?,
        total.to_string()
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .query_single("[data-practice-completed]")
            .await?
            .text()
            .await?,
        total.to_string()
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-skipped]")
            .await?
            .is_empty()
    );
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-local-summary] [role='progressbar']")
            .await?
            .is_empty()
    );
    driver.query_single("[data-practice-mistakes]").await?;
    ctx.checkpoint(&format!("{}-practice-finished", exercise.id()))
        .await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-practice-history-notice]")
            .await?
            .is_empty()
    );
    driver.refresh().await?;
    driver
        .query_single(
            "[data-component='practice-session-unavailable'][data-session-error='not-found']",
        )
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        driver.current_url().await?,
        url,
        "Reload must not silently start a new session"
    );
    zipeek_e2e::e2e_ensure!(
        driver.find_all_css("[data-practice-local-summary], [data-practice-authored-exercise], [data-practice-sentence-builder], [data-practice-sentence-transformation], [data-practice-spot-mistake]").await?.is_empty(),
        "A finalized temporary session must not reappear after history handling removed it"
    );
    driver
        .click("[data-component='practice-session-unavailable'] a[href='#/practice']")
        .await?;
    driver
        .query_single("[data-practice-start]:not([disabled])")
        .await?;
    Ok(())
}

async fn cloze_session(ctx: ScenarioContext) -> HarnessResult<()> {
    complete(ctx, Exercise::FillBlank).await
}
async fn dictation_session(ctx: ScenarioContext) -> HarnessResult<()> {
    complete(ctx, Exercise::Dictation).await
}
async fn builder_session(ctx: ScenarioContext) -> HarnessResult<()> {
    complete(ctx, Exercise::SentenceBuilder).await
}
async fn transformation_session(ctx: ScenarioContext) -> HarnessResult<()> {
    complete(ctx, Exercise::Transformation).await
}
async fn mistake_session(ctx: ScenarioContext) -> HarnessResult<()> {
    complete(ctx, Exercise::SpotMistake).await
}

#[derive(serde::Deserialize)]
struct SessionProbe {
    current: Option<usize>,
    revision: Option<u64>,
    observations: usize,
}

async fn session_probe(driver: &WebDriver) -> HarnessResult<SessionProbe> {
    Ok(driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/session_snapshot.js"),
            vec![],
        )
        .await?
        .convert::<SessionProbe>()?)
}

async fn concurrent_cloze_continue(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/settings?section=learning").await?;
    driver
        .click("[data-personal-learning-history-toggle]")
        .await?;
    driver
        .query_with_text("[data-learning-recording-status]", "Learning is enabled")
        .await?;
    let total = launch(&ctx, Exercise::FillBlank).await?;
    zipeek_e2e::e2e_ensure!(total >= 2);
    grade_cloze(driver).await?;
    let url = driver.current_url().await?;
    let original = driver.window().await?;
    let other = driver.new_tab().await?;
    driver.switch_to_window(other.clone()).await?;
    driver.goto(url.as_str()).await?;
    driver
        .query_with_text(
            "[data-practice-step-progress]",
            &format!("Exercise 1 of {total}"),
        )
        .await?;
    grade_cloze(driver).await?;
    let before = session_probe(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(before.current, Some(0));
    driver.switch_to_window(original.clone()).await?;
    let held = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/hold_session_lock.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(held);
    let continue_selector = "[data-practice-authored-exercise] [data-practice-feedback] button";
    driver.click(continue_selector).await?;
    driver.switch_to_window(other.clone()).await?;
    driver.click(continue_selector).await?;
    let queued = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/await_session_lock_contenders.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    driver.switch_to_window(original.clone()).await?;
    driver
        .execute("window.releasePracticeMutationLock();", vec![])
        .await?;
    zipeek_e2e::e2e_ensure!(
        queued,
        "Both Continue actions must queue behind the same lock"
    );
    for window in [original.clone(), other.clone()] {
        driver.switch_to_window(window).await?;
        driver
            .query_with_text(
                "[data-practice-step-progress]",
                &format!("Exercise 2 of {total}"),
            )
            .await?;
        let saved = session_probe(driver).await?;
        zipeek_e2e::e2e_ensure_eq!(saved.current, Some(1));
        zipeek_e2e::e2e_ensure_eq!(saved.observations, 1);
        zipeek_e2e::e2e_ensure_eq!(saved.revision, before.revision.map(|revision| revision + 1));
    }
    driver.close_window().await?;
    driver.switch_to_window(original).await?;
    // Simulate a missing journal write after durable exercise progress.
    let removed = driver
        .execute(
            include_str!("../fixtures/browser_probes/practice/remove_observation.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(removed);
    for index in 2..=total {
        driver
            .query_with_text(
                "[data-practice-step-progress]",
                &format!("Exercise {index} of {total}"),
            )
            .await?;
        answer(driver, Exercise::FillBlank).await?;
    }
    driver.query_single("[data-practice-local-summary]").await?;
    let reconciled = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/await_reconciled_completion.js"),
            vec![serde_json::json!(total)],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        reconciled,
        "Finalisation must repair missing evidence before removing the session"
    );
    Ok(())
}

#[tokio::test]
async fn authored_session_completion() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run("cloze-all-rounds-cleanup", cloze_session)
        .await?;
    harness
        .run("dictation-all-rounds-cleanup", dictation_session)
        .await?;
    harness
        .run("sentence-builder-all-rounds-cleanup", builder_session)
        .await?;
    harness
        .run(
            "sentence-transformation-all-rounds-cleanup",
            transformation_session,
        )
        .await?;
    harness
        .run("spot-mistake-all-rounds-cleanup", mistake_session)
        .await?;
    harness
        .run("cloze-concurrent-continue", concurrent_cloze_continue)
        .await?;
    harness.finish().await
}
