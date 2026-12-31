mod matching;
mod studio;

pub use matching::matching;
pub use studio::studio;

use appium_client::commands::AppiumCommand;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::{Instant, sleep};
use zipeek_e2e::{
    HarnessResult,
    harness::{android::AndroidSession, dom::DomSession},
    page_objects::database,
};

async fn ready(session: &AndroidSession) -> HarnessResult<()> {
    session.webview().await?;
    database::enter_application(&session.client).await?;
    database::wait_ready(&session.client).await
}

async fn wait(session: &AndroidSession, expression: &str, label: &str) -> HarnessResult<Value> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let value = session
            .client
            .script(&format!("return ({expression});"), vec![])
            .await?;
        if value != Value::Bool(false) && !value.is_null() {
            return Ok(value);
        }
        if Instant::now() >= deadline {
            return Err(format!("Android timed out waiting for {label}: {value}").into());
        }
        sleep(Duration::from_millis(150)).await;
    }
}

async fn element(session: &AndroidSession, selector: &str) -> HarnessResult<()> {
    let label = format!("enabled element {selector}");
    let selector = serde_json::to_string(selector).map_err(|error| error.to_string())?;
    wait(session, &format!("(()=>{{const e=document.querySelector({selector});return !!e && !e.disabled && !e.closest('[inert]') && e.getBoundingClientRect().width>0;}})()"), &label).await?;
    Ok(())
}

async fn tap(session: &AndroidSession, selector: &str) -> HarnessResult<()> {
    element(session, selector).await?;
    session.tap(selector).await
}

async fn dismiss_keyboard(session: &AndroidSession) -> HarnessResult<()> {
    let shown = session
        .client
        .issue_cmd(AppiumCommand::Custom(
            "GET".parse().expect("fixed HTTP method"),
            "appium/device/is_keyboard_shown".into(),
            None,
        ))
        .await
        .map_err(|error| format!("Android keyboard command: {error}"))?;
    if shown == true {
        session
            .client
            .issue_cmd(AppiumCommand::Custom(
                "POST".parse().expect("fixed HTTP method"),
                "appium/device/hide_keyboard".into(),
                Some(json!({})),
            ))
            .await
            .map_err(|error| format!("Android keyboard command: {error}"))?;
    }
    Ok(())
}
