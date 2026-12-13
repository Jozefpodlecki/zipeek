use super::HarnessResult;
use appium_client::{
    AndroidClient,
    find::{AppiumFind, By as AppiumBy},
};
use serde_json::Value;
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
        self.find_by(AppiumBy::custom_kind("css selector", selector))
            .await
            .map_err(|error| format!("Appium locate {selector}: {error}"))?
            .click()
            .await
            .map_err(|error| format!("Appium click {selector}: {error}").into())
    }
    async fn script(&self, source: &str, arguments: Vec<Value>) -> HarnessResult<Value> {
        self.execute(source, arguments)
            .await
            .map_err(|error| format!("Appium script: {error}").into())
    }

    async fn fill(&self, selector: &str, value: &str) -> HarnessResult<()> {
        let element = self
            .find_by(AppiumBy::custom_kind("css selector", selector))
            .await
            .map_err(|error| format!("Appium input {selector}: {error}"))?;
        element
            .clear()
            .await
            .map_err(|error| format!("Appium clear {selector}: {error}"))?;
        element
            .send_keys(value)
            .await
            .map_err(|error| format!("Appium type {selector}: {error}"))?;
        Ok(())
    }
}
