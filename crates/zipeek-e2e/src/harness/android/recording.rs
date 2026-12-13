use crate::harness::{HarnessResult, execution::preserve_failure};
use appium_client::{AndroidClient, commands::recording::CanRecordScreen};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{fs, time::timeout};

pub struct Recording {
    attempted: bool,
    directory: PathBuf,
}

impl Recording {
    pub fn new(directory: &Path) -> Self {
        Self {
            attempted: false,
            directory: directory.to_owned(),
        }
    }

    pub async fn start(&mut self, client: &AndroidClient) -> HarnessResult<()> {
        self.attempted = true;
        client
            .start_recording_screen()
            .await
            .map_err(|error| format!("Android recording start: {error}"))?;
        Ok(())
    }

    pub async fn stop(&mut self, client: &AndroidClient) -> HarnessResult<()> {
        if !self.attempted {
            return Ok(());
        }
        self.attempted = false;
        let recording = match timeout(Duration::from_secs(30), client.stop_recording_screen()).await
        {
            Ok(Ok(encoded)) => self.save(&encoded).await,
            Ok(Err(error)) => Err(format!("Android recording stop: {error}").into()),
            Err(_) => Err("Android recording stop timed out".into()),
        };
        let status = json!({"passed": recording.is_ok(), "failure": recording.as_ref().err().map(ToString::to_string)});
        let report = fs::write(self.directory.join("recording.json"), status.to_string())
            .await
            .map_err(Into::into);
        preserve_failure(recording, report)
    }

    async fn save(&self, encoded: &str) -> HarnessResult<()> {
        let bytes = STANDARD
            .decode(encoded)
            .map_err(|error| format!("Invalid Android recording: {error}"))?;
        if bytes.is_empty() {
            return Err("Android recording was empty".into());
        }
        fs::write(self.directory.join("recording.mp4"), bytes).await?;
        Ok(())
    }
}
