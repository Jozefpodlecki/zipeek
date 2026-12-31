use super::*;
use serde_json::json;
use tokio::time::timeout;
use zipeek_e2e::page_objects::browser;

pub async fn matching(session: &mut AndroidSession, pinyin: bool) -> HarnessResult<()> {
    ready(session).await?;
    let saved = session.client.script("return Object.keys(localStorage).filter(k=>k.startsWith('zipeek.practice.session.v1.'));", vec![]).await?;
    if saved.as_array().is_none_or(|items| !items.is_empty()) {
        return Err(
            "An existing Practice session is present; Android E2E will not discard it".into(),
        );
    }
    let preferences = session
        .client
        .script(
            include_str!("../../fixtures/browser_probes/android/practice_preferences.js"),
            vec![false.into(), Value::Null],
        )
        .await?;
    let result = timeout(Duration::from_secs(100), exercise(session, pinyin)).await;
    let cleanup = timeout(Duration::from_secs(30), discard_owned(session)).await;
    let restored = timeout(
        Duration::from_secs(15),
        session.client.script(
            include_str!("../../fixtures/browser_probes/android/practice_preferences.js"),
            vec![true.into(), preferences],
        ),
    )
    .await;
    result.map_err(|error| format!("Android Matching journey timed out: {error}"))??;
    cleanup.map_err(|error| format!("Android Matching cleanup timed out: {error}"))??;
    restored
        .map_err(|error| format!("Android Matching preference restoration timed out: {error}"))??;
    Ok(())
}

async fn exercise(session: &AndroidSession, pinyin: bool) -> HarnessResult<()> {
    browser::navigate_hash(&session.client, "/practice").await?;
    tap(session, "[data-practice-path='advanced']").await?;
    let ids = wait(session, "(()=>{const e=[...document.querySelectorAll('[data-practice-exercise]')];return e.length?e.map(x=>({id:x.dataset.practiceExercise,selected:x.getAttribute('aria-pressed')==='true'})):null;})()", "exercise catalogue").await?;
    for item in ids.as_array().ok_or("Invalid exercise catalogue")? {
        let id = item["id"].as_str().ok_or("Missing exercise identity")?;
        if item["selected"].as_bool() != Some(id == "matching") {
            tap(session, &format!("[data-practice-exercise='{id}']")).await?;
        }
    }
    tap(session, "[data-practice-exercise-stage='configure']").await?;
    element(session, "[data-setup-choice='hanzi-eng']").await?;
    let formats = session.client.script("return [...document.querySelectorAll('[data-setup-choice]')].filter(e=>['hanzi-eng','pinyin-hanzi','audio-hanzi','audio-meaning','eng-pinyin'].includes(e.dataset.setupChoice)).map(e=>({id:e.dataset.setupChoice,selected:e.getAttribute('aria-pressed')==='true'}));", vec![]).await?;
    for item in formats.as_array().ok_or("Missing Matching formats")? {
        let id = item["id"].as_str().ok_or("Missing format identity")?;
        if item["selected"].as_bool() != Some(id == "hanzi-eng") {
            tap(session, &format!("[data-setup-choice='{id}']")).await?;
        }
    }
    let checked = session
        .client
        .script(
            "return document.querySelector('[data-matching-pinyin] input')?.checked;",
            vec![],
        )
        .await?;
    if checked != json!(pinyin) {
        tap(session, "[data-matching-pinyin] label").await?;
    }
    tap(session, "[data-practice-continue]:not(:disabled)").await?;
    element(
        session,
        "[data-practice-step='vocabulary'][aria-current='step']",
    )
    .await?;
    let dictionary = session.client.script("return document.querySelector('[data-vocabulary-dictionary]')?.getAttribute('aria-pressed');", vec![]).await?;
    if dictionary != "true" {
        tap(session, "[data-vocabulary-dictionary]").await?;
    }
    let only = session
        .client
        .script(
            "return !!document.querySelector('[data-material-dictionary-only]');",
            vec![],
        )
        .await?;
    if only == true {
        tap(session, "[data-material-dictionary-only]").await?;
    }
    tap(session, "[data-practice-continue]:not(:disabled)").await?;
    tap(session, "[data-mode-picker] [data-setup-choice='5']").await?;
    tap(session, "[data-practice-start]:not(:disabled)").await?;
    let owned = wait(
        session,
        "location.hash.match(/\\/practice\\/session\\/([^/?]+)/)?.[1] || null",
        "new Practice identity",
    )
    .await?;
    session
        .client
        .script(
            "window.androidMatchingSession=arguments[0]; return true;",
            vec![owned],
        )
        .await?;
    wait(session, "!!document.querySelector('[data-practice-exercise-transition][data-state=ready] [data-matching-board]')", "Matching board").await?;
    let layout = session
        .client
        .execute_async(
            include_str!("../../fixtures/browser_probes/practice/matching_polygon_layout.js"),
            vec![],
        )
        .await
        .map_err(|error| format!("Android Matching geometry: {error}"))?;
    if layout["settled"] != true
        || layout["failures"]
            .as_array()
            .is_none_or(|items| !items.is_empty())
    {
        return Err(format!("Android Matching layout failed: {layout}").into());
    }
    let readings = session.client.script("return !!document.querySelector('[data-matching-board] .polygon-tile-content span.text-muted');", vec![]).await?;
    if readings != json!(pinyin) {
        return Err("Matching Pinyin does not match its configured visibility".into());
    }
    session.checkpoint("matching-layout").await?;
    let ids = session.client.script("return [...document.querySelectorAll('[data-matching-side=prompt]')].map(e=>e.dataset.matchingWordId);", vec![]).await?;
    let ids: Vec<String> =
        serde_json::from_value(ids).map_err(|error| format!("Invalid pair identities: {error}"))?;
    if ids.len() < 2 {
        return Err("Matching needs at least two real pairs".into());
    }
    tap(
        session,
        &format!(
            "[data-matching-side=prompt][data-matching-word-id='{}']",
            ids[0]
        ),
    )
    .await?;
    tap(
        session,
        &format!(
            "[data-matching-side=answer][data-matching-word-id='{}']",
            ids[1]
        ),
    )
    .await?;
    wait(session, "document.querySelector('[data-matching-progress]')?.textContent.includes('1 incorrect attempts')", "incorrect pair feedback").await?;
    session.checkpoint("matching-incorrect-pair").await?;
    for id in &ids {
        tap(
            session,
            &format!("[data-matching-side=prompt][data-matching-word-id='{id}']"),
        )
        .await?;
        tap(
            session,
            &format!("[data-matching-side=answer][data-matching-word-id='{id}']"),
        )
        .await?;
        wait(session, &format!("document.querySelectorAll('[data-matching-word-id=\"{id}\"][data-matching-matched]').length===2"), "correctly matched pair").await?;
    }
    session.checkpoint("matching-all-pairs-complete").await?;
    tap(
        session,
        "[data-practice-continue][data-exercise-kind='local-quiz']:not(:disabled)",
    )
    .await?;
    wait(session, "(()=>{const saved=JSON.parse(localStorage.getItem('zipeek.practice.session.v1.'+window.androidMatchingSession)||'null');return saved?.current===1 && !!document.querySelector('[data-practice-exercise-transition][data-state=ready] [data-matching-board]');})()", "advanced second Matching round").await?;
    session.checkpoint("matching-next-round-ready").await
}

async fn discard_owned(session: &AndroidSession) -> HarnessResult<()> {
    let owned = session.client.script("return !!window.androidMatchingSession && location.hash.includes(window.androidMatchingSession);", vec![]).await?;
    if owned == true {
        tap(session, "[data-practice-exit]").await?;
        tap(session, "[data-practice-discard]").await?;
        wait(
            session,
            "!localStorage.getItem('zipeek.practice.session.v1.'+window.androidMatchingSession)",
            "discarded E2E session",
        )
        .await?;
    }
    Ok(())
}
