use serde_json::{Value, json};
use std::fs;
use zipeek_e2e::page_objects::WebDriverActions;
use zipeek_e2e::page_objects::type_exercise as typing;
use zipeek_e2e::{ChromeDevTools, Harness, HarnessResult, ScenarioContext, SuiteKind};

const INSTALL_TRACE: &str = include_str!("../fixtures/browser_probes/practice/exchange_trace.js");
const AWAIT_TRACE: &str =
    include_str!("../fixtures/browser_probes/practice/await_exchange_trace.js");

async fn collect(ctx: &ScenarioContext, label: &str, previous: &str) -> HarnessResult<Value> {
    let trace = ctx
        .driver
        .execute_async(AWAIT_TRACE, vec![json!(previous)])
        .await?
        .convert::<Value>()?;
    fs::write(
        ctx.artifacts.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&trace).map_err(|error| error.to_string())?,
    )?;
    zipeek_e2e::e2e_ensure!(
        trace["complete"] == true,
        "Exercise did not become ready: {label}"
    );
    Ok(trace)
}

fn assert_exchange(trace: &Value, delayed: bool, reduced: bool) -> HarnessResult<()> {
    let frames = trace["frames"].as_array().ok_or("Missing frame samples")?;
    zipeek_e2e::e2e_ensure!(frames.len() >= 8, "Missing animation frame coverage");
    zipeek_e2e::e2e_ensure_eq!(trace["delayed"], json!(delayed));
    let baseline = frames
        .iter()
        .find(|frame| frame["exercise"].is_object())
        .ok_or("Missing exercise rectangle")?;
    for frame in frames {
        zipeek_e2e::e2e_ensure!(
            frame["loading"] == false,
            "Loading vocabulary was exposed: {frame}"
        );
        zipeek_e2e::e2e_ensure!(
            frame["scrollHeight"].as_f64() <= frame["clientHeight"].as_f64(),
            "Transient document overflow: {frame}"
        );
        zipeek_e2e::e2e_ensure_eq!(frame["scrollY"], baseline["scrollY"]);
        match frame["state"].as_str() {
            Some("preparing" | "exchanging") => {
                zipeek_e2e::e2e_ensure_eq!(frame["inert"], json!(true));
            }
            Some("ready" | "waiting-for-generation") => {
                zipeek_e2e::e2e_ensure_eq!(frame["inert"], json!(false));
            }
            _ => {}
        }
        for surface in ["workspace", "exercise"] {
            for dimension in ["x", "y", "width"] {
                let before = baseline[surface][dimension]
                    .as_f64()
                    .ok_or("Missing baseline dimension")?;
                let after = frame[surface][dimension]
                    .as_f64()
                    .ok_or("Exercise disappeared during exchange")?;
                zipeek_e2e::e2e_ensure!(
                    (before - after).abs() <= 1.0,
                    "Layout changed during exchange: {surface}.{dimension}: {before} -> {after}"
                );
            }
        }
    }
    let animated = frames.iter().any(|frame| frame["state"] == "exchanging");
    zipeek_e2e::e2e_ensure_eq!(
        animated,
        !reduced,
        "Animato lifecycle must honor reduced motion"
    );
    if delayed {
        let preparing = frames
            .iter()
            .filter(|frame| frame["busy"] == "true")
            .count();
        zipeek_e2e::e2e_ensure!(
            preparing >= 25,
            "Delayed preparation was not observed frame by frame"
        );
    }
    Ok(())
}

fn assert_entry(trace: &Value) -> HarnessResult<()> {
    for frame in trace["frames"].as_array().ok_or("Missing entry frames")? {
        if frame["session"] == true {
            zipeek_e2e::e2e_ensure!(
                frame["loading"] == false,
                "Entry exposed vocabulary loading: {frame}"
            );
            zipeek_e2e::e2e_ensure!(
                frame["scrollHeight"].as_f64() <= frame["clientHeight"].as_f64(),
                "Entry introduced overflow: {frame}"
            );
            zipeek_e2e::e2e_ensure_eq!(frame["scrollY"], json!(0));
        }
    }
    Ok(())
}

async fn vocabulary_journey(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ChromeDevTools::new(driver)
        .viewport(1440, 1000, false)
        .await?;
    ChromeDevTools::new(driver).reduced_motion(false).await?;
    ctx.add_init_script(INSTALL_TRACE).await?;
    driver.execute(INSTALL_TRACE, vec![]).await?;
    typing::launch(&ctx, false).await?;
    driver
        .execute("window.practiceExchangeTrace.begin(false)", vec![])
        .await?;
    collect(&ctx, "vocabulary-ready", "").await?;
    for delayed in [false, true] {
        let input = driver.element(typing::INPUT).await?;
        let expected = input
            .attr("placeholder")
            .await?
            .ok_or("Missing visible vocabulary hint")?;
        input.send_keys(expected).await?;
        driver.click(typing::CHECK).await?;
        driver.query_single(typing::FEEDBACK).await?;
        let previous = driver
            .element("[data-practice-exercise-frame]")
            .await?
            .attr("aria-label")
            .await?
            .ok_or("Missing exercise identity")?;
        driver
            .execute(
                "window.practiceExchangeTrace.begin(arguments[0])",
                vec![json!(delayed)],
            )
            .await?;
        driver.click(typing::CONTINUE).await?;
        let label = if delayed {
            "delayed-vocabulary-exchange"
        } else {
            "normal-vocabulary-exchange"
        };
        let trace = collect(&ctx, label, &previous).await?;
        assert_exchange(&trace, delayed, false)?;
    }
    let expected = driver
        .element(typing::INPUT)
        .await?
        .attr("placeholder")
        .await?;
    ctx.add_init_script("window.practiceExchangeTrace.begin(true)")
        .await?;
    driver.refresh().await?;
    let trace = collect(&ctx, "vocabulary-resumption", "").await?;
    assert_entry(&trace)?;
    zipeek_e2e::e2e_ensure_eq!(
        driver
            .element(typing::INPUT)
            .await?
            .attr("placeholder")
            .await?,
        expected
    );
    let input = driver.element(typing::INPUT).await?;
    input
        .send_keys(
            input
                .attr("placeholder")
                .await?
                .ok_or("Missing visible vocabulary hint")?,
        )
        .await?;
    driver.click(typing::CHECK).await?;
    driver.query_single(typing::FEEDBACK).await?;
    driver.execute("window.practiceExchangeTrace.begin(true); window.practiceExchangeTrace.autoRelease = false", vec![]).await?;
    driver.click(typing::CONTINUE).await?;
    let cancelled = driver
        .execute_async(
            include_str!("../fixtures/browser_probes/practice/cancel_pending_exchange.js"),
            vec![],
        )
        .await?
        .convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        cancelled,
        "A superseded vocabulary response changed the current route"
    );

    Ok(())
}

async fn layout_journey(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ChromeDevTools::new(driver)
        .viewport(1440, 1000, false)
        .await?;
    ChromeDevTools::new(driver).reduced_motion(false).await?;
    ctx.add_init_script(INSTALL_TRACE).await?;
    driver.execute(INSTALL_TRACE, vec![]).await?;
    ctx.open_route("/practice").await?;
    driver.click("[data-practice-path='quick']").await?;
    for tile in driver.find_all_css("[data-practice-exercise]").await? {
        let target =
            tile.attr("data-practice-exercise").await?.as_deref() == Some("multiple-choice");
        if (tile.attr("aria-pressed").await?.as_deref() == Some("true")) != target {
            tile.click().await?;
        }
    }
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .click("[data-practice-continue]:not([disabled])")
        .await?;
    driver
        .execute("window.practiceExchangeTrace.begin(false)", vec![])
        .await?;
    driver
        .click("[data-practice-start]:not([disabled])")
        .await?;
    let initial = collect(&ctx, "initial-entry", "").await?;
    let mut exchanges = Vec::new();
    for (delayed, reduced) in [(false, false), (true, false), (true, true)] {
        ChromeDevTools::new(driver).reduced_motion(reduced).await?;
        driver
            .click("[data-mcq-exercise] [role='group'] button:first-child")
            .await?;
        driver.query_single("[data-mcq-feedback]").await?;
        let previous = driver
            .element("[data-practice-exercise-frame]")
            .await?
            .attr("aria-label")
            .await?
            .ok_or("Missing exercise identity")?;
        driver
            .execute(
                "window.practiceExchangeTrace.begin(arguments[0])",
                vec![json!(delayed)],
            )
            .await?;
        driver
            .click("[data-practice-continue][data-exercise-kind='local-quiz']")
            .await?;
        let label = if reduced {
            "reduced-motion-exchange"
        } else if delayed {
            "delayed-exchange"
        } else {
            "normal-exchange"
        };
        let trace = collect(&ctx, label, &previous).await?;
        exchanges.push((trace, delayed, reduced));
    }
    let prompt = driver.element("[data-mcq-prompt]").await?.text().await?;
    ctx.add_init_script("window.practiceExchangeTrace.begin(true)")
        .await?;
    driver.refresh().await?;
    let trace = collect(&ctx, "resumption", "").await?;
    zipeek_e2e::e2e_ensure!(
        trace["delayed"] == true,
        "Resumption did not exercise delayed vocabulary"
    );
    zipeek_e2e::e2e_ensure_eq!(
        driver.element("[data-mcq-prompt]").await?.text().await?,
        prompt
    );
    assert_entry(&initial)?;
    assert_entry(&trace)?;
    for (trace, delayed, reduced) in &exchanges {
        assert_exchange(trace, *delayed, *reduced)?;
    }
    ChromeDevTools::new(driver)
        .viewport(800, 400, false)
        .await?;
    let can_scroll = driver.execute("window.scrollTo(0, document.documentElement.scrollHeight); return document.documentElement.scrollHeight > document.documentElement.clientHeight && window.scrollY > 0", vec![]).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        can_scroll,
        "Legitimate document scrolling must remain available"
    );
    Ok(())
}

#[tokio::test]
async fn vocabulary_exchanges_preserve_workspace_geometry() -> HarnessResult<()> {
    for kind in [SuiteKind::Root, SuiteKind::Pages] {
        let mut harness = Harness::start(kind).await?;
        let result = harness
            .run("practice_exchange_layout", layout_journey)
            .await;
        let result = match result {
            Ok(()) => {
                harness
                    .run("vocabulary_exchange_layout", vocabulary_journey)
                    .await
            }
            Err(error) => Err(error),
        };
        let cleanup = harness.finish().await;
        result.and(cleanup)?;
    }
    Ok(())
}
