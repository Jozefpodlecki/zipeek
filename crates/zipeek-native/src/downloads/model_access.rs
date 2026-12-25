use super::*;
use std::time::Duration;

const MODEL_ACCESS_TIMEOUT: Duration = Duration::from_secs(30);
const MODEL_ACCESS_POLL: Duration = Duration::from_millis(50);

impl NativeDownloads {
    pub async fn service_environment(
        &self,
        service: String,
        cancelled: impl Fn() -> bool,
    ) -> Result<HashMap<String, PathBuf>> {
        self.service_environment_with_timeout(service, cancelled, MODEL_ACCESS_TIMEOUT)
            .await
    }

    async fn service_environment_with_timeout(
        &self,
        service: String,
        cancelled: impl Fn() -> bool,
        timeout: Duration,
    ) -> Result<HashMap<String, PathBuf>> {
        let acquire = async {
            let gate = self.0.model_access.clone().lock_owned().await;
            loop {
                let root = self.0.root.clone();
                let attempt = tokio::task::spawn_blocking(move || storage::lock(&root))
                    .await
                    .map_err(|error| {
                        DownloadError::Invalid(format!("Model access task failed: {error}"))
                    })?;
                match attempt {
                    Ok(lock) => return Ok((gate, lock)),
                    Err(DownloadError::Busy) => tokio::time::sleep(MODEL_ACCESS_POLL).await,
                    Err(error) => return Err(error),
                }
            }
        };
        let cancellation = async {
            loop {
                if self.0.closing.load(Ordering::Acquire) || cancelled() {
                    return;
                }
                tokio::time::sleep(MODEL_ACCESS_POLL).await;
            }
        };
        let (gate, lock) = tokio::select! {
            biased;
            _ = cancellation => return Err(DownloadError::Cancelled),
            result = tokio::time::timeout(timeout, acquire) => {
                result.map_err(|_| DownloadError::ModelAccessTimeout)??
            }
        };
        if self.0.closing.load(Ordering::Acquire) || cancelled() {
            return Err(DownloadError::Cancelled);
        }
        let downloads = self.clone();
        let result = tokio::task::spawn_blocking(move || {
            let _gate = gate;
            let _lock = lock;
            downloads.environment_locked(&service)
        })
        .await
        .map_err(|error| {
            DownloadError::Invalid(format!("Model resolution task failed: {error}"))
        })?;
        if self.0.closing.load(Ordering::Acquire) || cancelled() {
            return Err(DownloadError::Cancelled);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process, sync::atomic::AtomicU64};

    fn downloads() -> NativeDownloads {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        NativeDownloads::new(env::temp_dir().join(format!(
            "zipeek-model-access-{}-{}",
            process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
        .unwrap()
    }

    #[tokio::test]
    async fn concurrent_service_resolution_waits_for_shared_operation_then_succeeds() {
        let models = downloads();
        let lock = storage::lock(&models.0.root).unwrap();
        let speech = models.service_environment("speech".into(), || false);
        let image = models.service_environment("image".into(), || false);
        let release = async {
            tokio::time::sleep(Duration::from_millis(150)).await;
            drop(lock);
        };
        let (speech, image, ()) = tokio::join!(speech, image, release);
        assert!(speech.unwrap().is_empty());
        assert!(image.unwrap().is_empty());
        drop(storage::lock(&models.0.root).unwrap());
        fs::remove_dir_all(&models.0.root).unwrap();
    }

    #[tokio::test]
    async fn contention_times_out_and_releases_the_queue_for_retry() {
        let models = downloads();
        let lock = storage::lock(&models.0.root).unwrap();
        assert!(matches!(
            models
                .service_environment_with_timeout(
                    "speech".into(),
                    || false,
                    Duration::from_millis(75)
                )
                .await,
            Err(DownloadError::ModelAccessTimeout)
        ));
        drop(lock);
        assert!(
            models
                .service_environment("speech".into(), || false)
                .await
                .unwrap()
                .is_empty()
        );
        fs::remove_dir_all(&models.0.root).unwrap();
    }

    #[tokio::test]
    async fn shutdown_cancels_requests_queued_behind_model_access() {
        let models = downloads();
        let gate = models.0.model_access.lock().await;
        let request = models.service_environment("speech".into(), || false);
        let shutdown = async {
            tokio::time::sleep(Duration::from_millis(75)).await;
            models.cancel_all();
        };
        let (result, ()) = tokio::join!(request, shutdown);
        assert!(matches!(result, Err(DownloadError::Cancelled)));
        drop(gate);
        fs::remove_dir_all(&models.0.root).unwrap();
    }

    #[tokio::test]
    async fn host_shutdown_cancels_file_lock_wait_without_resolving_models() {
        let models = downloads();
        let lock = storage::lock(&models.0.root).unwrap();
        let closing = AtomicBool::new(false);
        let request =
            models.service_environment("speech".into(), || closing.load(Ordering::Acquire));
        let shutdown = async {
            tokio::time::sleep(Duration::from_millis(75)).await;
            closing.store(true, Ordering::Release);
        };
        let (result, ()) = tokio::join!(request, shutdown);
        assert!(matches!(result, Err(DownloadError::Cancelled)));
        drop(lock);
        assert!(
            models
                .service_environment("image".into(), || false)
                .await
                .unwrap()
                .is_empty()
        );
        fs::remove_dir_all(&models.0.root).unwrap();
    }

    #[tokio::test]
    async fn invalid_speech_selection_does_not_block_another_service() {
        let models = downloads();
        models
            .save_selection(
                ModelSlot::Tts,
                Selection::External {
                    path: models.0.root.join("missing.safetensors"),
                },
            )
            .unwrap();
        let (speech, image) = tokio::join!(
            models.service_environment("speech".into(), || false),
            models.service_environment("image".into(), || false),
        );
        assert!(speech.is_err());
        assert!(image.unwrap().is_empty());
        fs::remove_dir_all(&models.0.root).unwrap();
    }
}
