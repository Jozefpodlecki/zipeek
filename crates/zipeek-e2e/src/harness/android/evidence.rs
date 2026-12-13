use super::AndroidDevice;
use crate::harness::{HarnessResult, execution::preserve_failure};
use appium_client::AndroidClient;
use serde_json::json;
use std::path::Path;
use tokio::fs;

pub async fn capture_device(device: &AndroidDevice, directory: &Path) -> HarnessResult<()> {
    let screenshot = device.screenshot(&directory.join("device.png")).await;
    let logs: HarnessResult<()> = async {
        fs::write(directory.join("logcat.txt"), device.logs().await?).await?;
        Ok(())
    }
    .await;
    let status = json!({
        "screenshot_failure": screenshot.as_ref().err().map(ToString::to_string),
        "logcat_failure": logs.as_ref().err().map(ToString::to_string)
    });
    let report = fs::write(directory.join("device-evidence.json"), status.to_string())
        .await
        .map_err(Into::into);
    preserve_failure(preserve_failure(screenshot, logs), report)
}

pub async fn capture(
    client: &AndroidClient,
    device: &AndroidDevice,
    directory: &Path,
) -> HarnessResult<()> {
    let device = capture_device(device, directory).await;
    let source: HarnessResult<()> = async {
        let source = client
            .source()
            .await
            .map_err(|error| format!("Appium page source: {error}"))?;
        fs::write(directory.join("page-source.txt"), source).await?;
        Ok(())
    }
    .await;
    let status = json!({
        "device_failure": device.as_ref().err().map(ToString::to_string),
        "page_source_failure": source.as_ref().err().map(ToString::to_string)
    });
    let report = fs::write(directory.join("evidence.json"), status.to_string())
        .await
        .map_err(Into::into);
    preserve_failure(preserve_failure(device, source), report)
}
