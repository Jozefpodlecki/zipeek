use super::HarnessResult;
use appium_client::{AndroidClient, commands::AppiumCommand, find::By as AppiumBy};
use serde_json::{Value, json};
use std::future::Future;
use thirtyfour::prelude::ElementQueryable;
use thirtyfour::{By, Key, WebDriver};

pub trait DomSession: Sync {
    fn click_css(&self, selector: &str) -> impl Future<Output = HarnessResult<()>> + Send;
    fn script(
        &self,
        source: &str,
        arguments: Vec<Value>,
    ) -> impl Future<Output = HarnessResult<Value>> + Send;
    fn fill(&self, selector: &str, value: &str) -> impl Future<Output = HarnessResult<()>> + Send;
}

impl DomSession for WebDriver {
    async fn click_css(&self, selector: &str) -> HarnessResult<()> {
        self.query(By::Css(selector))
            .single()
            .await?
            .click()
            .await?;
        Ok(())
    }
    async fn script(&self, source: &str, arguments: Vec<Value>) -> HarnessResult<Value> {
        Ok(self.execute(source, arguments).await?.json().clone())
    }

    async fn fill(&self, selector: &str, value: &str) -> HarnessResult<()> {
        let element = self.query(By::Css(selector)).single().await?;
        element.send_keys(Key::Control + "a").await?;
        element.send_keys(Key::Backspace).await?;
        element.send_keys(value).await?;
        Ok(())
    }
}

impl DomSession for AndroidClient {
    async fn click_css(&self, selector: &str) -> HarnessResult<()> {
        let id = android_element(self, selector).await?;
        android_element_command(self, &id, "click", json!({})).await
    }
    async fn script(&self, source: &str, arguments: Vec<Value>) -> HarnessResult<Value> {
        self.execute(source, arguments)
            .await
            .map_err(|error| format!("Appium script: {error}").into())
    }

    async fn fill(&self, selector: &str, value: &str) -> HarnessResult<()> {
        let id = android_element(self, selector).await?;
        let clear = (Key::Control + "a" + Key::Null + Key::Backspace).to_string();
        android_element_command(self, &id, "value", json!({"text":clear})).await?;
        android_element_command(self, &id, "value", json!({"text":value})).await?;
        let actual = self
            .script(
                "return document.querySelector(arguments[0])?.value;",
                vec![selector.into()],
            )
            .await?;
        if actual.as_str() != Some(value) {
            return Err(format!("Android input replacement failed for {selector}").into());
        }
        Ok(())
    }
}

async fn android_element(client: &AndroidClient, selector: &str) -> HarnessResult<String> {
    let value = client
        .issue_cmd(AppiumCommand::FindElement(AppiumBy::custom_kind(
            "css selector",
            selector,
        )))
        .await
        .map_err(|error| format!("Appium locate {selector}: {error}"))?;
    value["element-6066-11e4-a52e-4f735466cecf"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| {
            format!("Appium returned an invalid W3C element for {selector}: {value}").into()
        })
}

async fn android_element_command(
    client: &AndroidClient,
    id: &str,
    operation: &str,
    payload: Value,
) -> HarnessResult<()> {
    client
        .issue_cmd(AppiumCommand::Custom(
            "POST".parse().expect("fixed HTTP method"),
            format!("element/{id}/{operation}"),
            Some(payload),
        ))
        .await
        .map(|_: Value| ())
        .map_err(|error| format!("Appium element {operation}: {error}").into())
}
