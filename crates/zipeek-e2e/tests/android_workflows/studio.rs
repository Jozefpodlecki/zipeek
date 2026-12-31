use super::*;
use zipeek_e2e::page_objects::browser;

async fn search(session: &AndroidSession, word: &str) -> HarnessResult<()> {
    let open = session
        .client
        .script(
            "return !!document.querySelector('button[aria-label=\"Choose another word\"]');",
            vec![],
        )
        .await?;
    if open == true {
        tap(session, "button[aria-label='Choose another word']").await?;
    }
    tap(session, "[data-vocabulary-source='search']").await?;
    element(session, "#write-hanzi-search").await?;
    session
        .client
        .fill("#write-hanzi-search", &format!("contains:{word}"))
        .await?;
    dismiss_keyboard(session).await?;
    let word_json = serde_json::to_string(word).map_err(|error| error.to_string())?;
    let id = wait(session, &format!("(()=>{{const rows=[...document.querySelectorAll('#write-hanzi-suggestions [data-word-id]')];return rows.find(e=>e.querySelector('strong')?.textContent==={word_json})?.dataset.wordId || null;}})()"), "exact Studio word").await?;
    let id = id.as_str().ok_or("Invalid Studio result identity")?;
    tap(
        session,
        &format!("#write-hanzi-suggestions [data-word-id='{id}']"),
    )
    .await?;
    wait(
        session,
        "!!document.querySelector('[data-hanzi-canvas][data-hanzi-assessment=ready]')",
        "ready writing reference",
    )
    .await?;
    Ok(())
}

pub async fn studio(session: &mut AndroidSession) -> HarnessResult<()> {
    ready(session).await?;
    browser::navigate_hash(&session.client, "/hanzi-studio").await?;
    search(session, "\u{5929}\u{5730}").await?;
    tap(session, "button[aria-label='Next character']").await?;
    wait(session, "!!document.querySelector('[data-hanzi-canvas][data-hanzi-character=\"\u{5730}\"][data-hanzi-assessment=ready]')", "second character").await?;
    tap(session, "button[aria-label='Previous character']").await?;
    wait(session, "!!document.querySelector('[data-hanzi-canvas][data-hanzi-character=\"\u{5929}\"][data-hanzi-assessment=ready]')", "first character").await?;
    session.checkpoint("studio-character-navigation").await?;
    search(session, "\u{4e00}").await?;
    if session
        .client
        .script(
            include_str!(
                "../../fixtures/browser_probes/learning/writing_tailwind_mobile_layout.js"
            ),
            vec![],
        )
        .await?
        != true
    {
        return Err("Studio mobile layout overflows or disclosure is inconsistent".into());
    }
    session.checkpoint("studio-single-character-ready").await?;
    let points = session
        .client
        .script(
            include_str!("../../fixtures/browser_probes/android/studio_reference_path.js"),
            vec![],
        )
        .await?;
    let points: Vec<[f64; 2]> = serde_json::from_value(points)
        .map_err(|error| format!("Invalid reference points: {error}"))?;
    session.touch_path(&points).await?;
    wait(
        session,
        "!!document.querySelector('[data-hanzi-strokes-completed=\"1\"]')",
        "accepted native touch stroke",
    )
    .await?;
    session
        .checkpoint("studio-touch-character-complete")
        .await?;
    tap(session, "[data-action='reset-character']").await?;
    wait(
        session,
        "!!document.querySelector('[data-hanzi-strokes-completed=\"0\"]')",
        "reset stroke count",
    )
    .await?;
    tap(session, "[data-action='replay-hanzi-strokes']").await?;
    wait(
        session,
        "!!document.querySelector('[data-hanzi-replay]')",
        "started reference replay",
    )
    .await?;
    wait(
        session,
        "!document.querySelector('[data-hanzi-replay]')",
        "finished reference replay",
    )
    .await?;
    let completed = session.client.script("return document.querySelector('[data-hanzi-strokes-completed]')?.dataset.hanziStrokesCompleted;", vec![]).await?;
    if completed != "0" {
        return Err("Reference replay awarded a learner stroke".into());
    }
    session
        .checkpoint("studio-replay-does-not-award-credit")
        .await
}
