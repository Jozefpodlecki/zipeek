use thirtyfour::components::SelectElement;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

const SETUP: &str = "[data-game-setup='China Map Challenge']";
const MAP: &str = "[data-province-map]";
const REGIONS: &str = "[data-province-map] [data-region]";
const CHOICES: &str = "[data-province-choices] button";
const REVIEW: &str = "[data-province-review]";

async fn complete_game(ctx: ScenarioContext, difficulty: usize) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/province-quest").await?;
    driver.query_single(SETUP).await?;

    let difficulty_buttons = driver
        .find_all_css("[data-province-difficulty] button, [data-province-support] button")
        .await?;
    zipeek_e2e::e2e_ensure_eq!(difficulty_buttons.len(), 6);
    difficulty_buttons[difficulty].click().await?;

    difficulty_buttons[4].click().await?;
    driver
        .query_single("[data-province-start]")
        .await?
        .click()
        .await?;

    driver.query_single(MAP).await?;
    let workspace_fills_viewport = driver.execute(
        "const map = document.querySelector('[data-province-map]'); const r = map.getBoundingClientRect(); return Math.abs(r.width-innerWidth)<2 && Math.abs(r.height-innerHeight)<2 && !!document.querySelector('[data-province-question-panel]');",
        vec![],
    ).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        workspace_fills_viewport,
        "Map must fill the immersive viewport"
    );
    let burst_is_coalesced = driver.execute_async(
        "const done=arguments[arguments.length-1]; const svg=document.querySelector('[data-province-map] svg'); const path=svg.querySelector('[data-region]'); const box=svg.getBoundingClientRect(); const initial=svg.viewBox.baseVal.width; for(let i=0;i<3;i++) svg.dispatchEvent(new WheelEvent('wheel',{deltaY:-100,clientX:box.left+box.width/2,clientY:box.top+box.height/2,bubbles:true,cancelable:true})); requestAnimationFrame(()=>requestAnimationFrame(()=>done(Math.abs(svg.viewBox.baseVal.width-initial/Math.exp(.36))<.1 && path===svg.querySelector('[data-region]'))));",
        vec![],
    ).await?.convert::<bool>()?;
    zipeek_e2e::e2e_ensure!(
        burst_is_coalesced,
        "Wheel burst must accumulate without replacing region nodes"
    );
    driver
        .query_single("[data-province-map] button[aria-label='Reset map view']")
        .await?
        .click()
        .await?;
    driver.execute_async("const done=arguments[arguments.length-1]; requestAnimationFrame(()=>requestAnimationFrame(()=>done(true)));", vec![]).await?;

    for round in 0..10 {
        if round % 2 == 0 {
            if difficulty == 2 {
                driver.query_single(MAP).await?;
                let available_provinces = driver.find_all_css(REGIONS).await?;
                zipeek_e2e::e2e_ensure!(
                    !available_provinces.is_empty(),
                    "Hard mode must render an overview before choosing a province"
                );
                let province = driver.query_single("[data-province-quest] select").await?;

                SelectElement::new(&province)
                    .await?
                    .select_by_value("44")
                    .await?;
            }
            driver.query_first(REGIONS).await?;
            let regions = driver.find_all_css(REGIONS).await?;
            if difficulty != 2 {
                zipeek_e2e::e2e_ensure_eq!(regions.len(), 34);
            } else {
                zipeek_e2e::e2e_ensure!(!regions.is_empty());
            }
            zipeek_e2e::e2e_ensure_eq!(
                regions[0].attr("aria-label").await?.as_deref(),
                Some("Map region 1"),
                "Pre-answer map controls must not reveal region names"
            );
            if round == 0 {
                let help = driver.query_single("[data-province-prompt] button").await?;
                help.click().await?;
            }

            driver.query_first(REGIONS).await?.click().await?;
        } else {
            driver.query_single(MAP).await?;
            let highlighted = driver
                .find_all_css("[data-province-map] path[fill='var(--province-map-hint)']")
                .await?;
            zipeek_e2e::e2e_ensure_eq!(
                highlighted.len(),
                1,
                "Choice question highlights one region"
            );
            zipeek_e2e::e2e_ensure!(
                highlighted[0]
                    .attr("aria-label")
                    .await?
                    .unwrap_or_default()
                    .starts_with("Highlighted map region "),
                "Highlighted region must be announced without revealing its name"
            );
            let highlighted_id = highlighted[0].attr("data-region").await?;
            let choices = driver.find_all_css(CHOICES).await?;
            zipeek_e2e::e2e_ensure_eq!(choices.len(), 3);
            let mut selected_wrong = false;
            for choice in choices {
                if choice.attr("data-province-choice").await? != highlighted_id {
                    choice.click().await?;
                    selected_wrong = true;
                    break;
                }
            }
            zipeek_e2e::e2e_ensure!(selected_wrong, "A distractor must be available");
        }
        let review = driver.query_single(REVIEW).await?;
        if round % 2 == 1 {
            zipeek_e2e::e2e_ensure!(
                review.attr("data-correct").await?.as_deref() == Some("false"),
                "A deliberately wrong answer must be scored as incorrect"
            );
        }
        let after_answer = driver.find_all_css(CHOICES).await?;
        if round % 2 == 1 {
            zipeek_e2e::e2e_ensure_eq!(after_answer.len(), 3);
            for choice in after_answer {
                zipeek_e2e::e2e_ensure_eq!(choice.is_enabled().await?, false);
            }
        }
        driver
            .query_single("[data-province-review] button")
            .await?
            .click()
            .await?;
    }
    let completed = driver
        .query_single("[data-province-results] h1")
        .await?
        .text()
        .await?;
    zipeek_e2e::e2e_ensure_eq!(completed.as_str(), "China Map Challenge complete");
    driver
        .query_single("[data-province-results] button")
        .await?
        .click()
        .await?;
    driver.query_single(SETUP).await?;
    Ok(())
}

#[tokio::test]
async fn province_quest_all_difficulties_complete_both_modes() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run("province_quest_easy", |ctx| complete_game(ctx, 0))
        .await?;
    harness
        .run("province_quest_medium", |ctx| complete_game(ctx, 1))
        .await?;
    harness
        .run("province_quest_hard", |ctx| complete_game(ctx, 2))
        .await?;
    harness.finish().await
}

async fn endless_manual_finish(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/games/province-quest").await?;
    driver.query_single(SETUP).await?;
    driver
        .query_single("[data-province-rounds] button[aria-label='Endless locations']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-province-start]")
        .await?
        .click()
        .await?;
    for round in 0..11 {
        if round % 2 == 0 {
            driver.query_first(REGIONS).await?.click().await?;
        } else {
            driver.query_first(CHOICES).await?.click().await?;
        }
        driver.query_single(REVIEW).await?;
        driver
            .query_single("[data-province-review] button")
            .await?
            .click()
            .await?;
    }
    driver.query_single("[data-province-round='12']").await?;
    driver
        .query_single("[data-province-finish]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-province-result-metrics][data-answered='11']")
        .await?;
    Ok(())
}

#[tokio::test]
async fn province_quest_endless_can_finish_after_refill() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run(
            "province_quest_endless_can_finish_after_refill",
            endless_manual_finish,
        )
        .await;
    let cleanup = harness.finish().await;
    result.and(cleanup)
}
