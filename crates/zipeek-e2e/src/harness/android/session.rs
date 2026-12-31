use super::*;
use super::{evidence, recording::Recording};
use crate::harness::artifacts::valid_artifact_name;
use crate::harness::{HarnessResult, dom::DomSession};
use appium_client::{
    AndroidClient, ClientBuilder, capabilities::android::AndroidCapabilities,
    commands::contexts::SupportsContextSwitching,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    fs,
    time::{Instant, sleep, timeout},
};

pub struct AndroidSession {
    pub client: AndroidClient,
    pub device: AndroidDevice,
    pub artifacts: PathBuf,
    recording: Recording,
}

impl AndroidSession {
    pub async fn connect(
        config: &AndroidConfig,
        device: AndroidDevice,
        artifacts: &Path,
    ) -> HarnessResult<Self> {
        device.ensure_unlocked().await?;
        if let Some(driver) = &config.chromedriver
            && !driver.is_file()
        {
            return Err(format!(
                "Configured Android ChromeDriver is missing: {}",
                driver.display()
            )
            .into());
        }
        let capabilities = capabilities(config, device.serial(), artifacts);
        fs::write(
            artifacts.join("capabilities.json"),
            capabilities.to_string(),
        )
        .await?;
        let mut caps = AndroidCapabilities::new_uiautomator();
        for (key, value) in capabilities
            .as_object()
            .ok_or("Invalid Android capabilities")?
        {
            caps.insert(key.clone(), value.clone());
        }
        let client = timeout(
            Duration::from_secs(120),
            ClientBuilder::native(caps).connect(&config.url()),
        )
        .await
        .map_err(|_| "Appium session creation timed out after 120 seconds")?
        .map_err(|error| format!("Appium session creation: {error}"))?;
        Ok(Self {
            client,
            device,
            artifacts: artifacts.to_owned(),
            recording: Recording::new(artifacts),
        })
    }

    pub async fn native(&self) -> HarnessResult<()> {
        self.client
            .set_context("NATIVE_APP")
            .await
            .map_err(|error| format!("Appium native context: {error}").into())
    }

    pub async fn webview(&self) -> HarnessResult<()> {
        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            let contexts = self
                .client
                .available_contexts()
                .await
                .map_err(|error| format!("Appium contexts: {error}"))?;
            fs::write(
                self.artifacts.join("contexts.json"),
                json!(contexts).to_string(),
            )
            .await?;
            let matching: Vec<_> = contexts
                .iter()
                .filter(|name| name.starts_with("WEBVIEW_") && name.contains(APP_ID))
                .collect();
            match matching.as_slice() {
                [context] => {
                    self.client.set_context(context).await.map_err(|error| format!("Attach {context}: {error}; configure matching ZIPEEK_ANDROID_CHROMEDRIVER"))?;
                    let origin = self
                        .client
                        .script("return location.origin;", vec![])
                        .await?;
                    if origin != "http://tauri.localhost" && origin != "https://tauri.localhost" {
                        return Err(format!("Unexpected Zipeek WebView origin: {origin}").into());
                    }
                    return Ok(());
                }
                [] => {}
                _ => return Err(format!("Ambiguous Zipeek WebViews: {matching:?}").into()),
            }
            if Instant::now() >= deadline {
                return Err(
                    format!("No Zipeek WEBVIEW context after 45 seconds: {contexts:?}").into(),
                );
            }
            sleep(Duration::from_millis(300)).await;
        }
    }

    pub async fn start_recording(&mut self) -> HarnessResult<()> {
        self.recording.start(&self.client).await
    }

    pub async fn stop_recording(&mut self) -> HarnessResult<()> {
        self.recording.stop(&self.client).await
    }
    pub async fn checkpoint(&self, name: &str) -> HarnessResult<()> {
        if !valid_artifact_name(name) {
            return Err("Invalid Android checkpoint name".into());
        }
        self.device
            .screenshot(&self.artifacts.join(format!("{name}.png")))
            .await
    }

    pub async fn evidence(&self) -> HarnessResult<()> {
        evidence::capture(&self.client, &self.device, &self.artifacts).await
    }

    pub async fn close(self) -> HarnessResult<()> {
        timeout(Duration::from_secs(20), (*self.client).clone().close())
            .await
            .map_err(|_| "Appium close timed out".into())
            .and_then(|result| result.map_err(|error| format!("Appium close: {error}").into()))
    }
}

fn capabilities(config: &AndroidConfig, serial: &str, artifacts: &Path) -> Value {
    let mut caps = json!({
        "platformName": "Android", "appium:automationName": "UiAutomator2",
        "appium:udid": serial, "appium:appPackage": APP_ID,
        "appium:appActivity": ".MainActivity", "appium:noReset": true,
        "appium:forceAppLaunch": true,
        "appium:newCommandTimeout": 180, "appium:ensureWebviewsHavePages": true,
        "appium:skipUnlock": true,
        "appium:enableWebviewDetailsCollection": true,
        "appium:showChromedriverLog": true,
        "appium:chromedriverArgs": [format!("--log-path={}", artifacts.join("chromedriver.log").display())]
    });
    if let Some(driver) = &config.chromedriver {
        caps["appium:chromedriverExecutable"] = json!(driver);
    }
    caps
}
