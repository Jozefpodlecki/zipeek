use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};

const FOREGROUND_SLOTS: u32 = 16;

pub struct InferenceGate {
    permits: Arc<Semaphore>,
    foreground: watch::Sender<usize>,
}

impl InferenceGate {
    pub fn new() -> Self {
        let (foreground, _) = watch::channel(0);
        Self {
            permits: Arc::new(Semaphore::new(FOREGROUND_SLOTS as usize)),
            foreground,
        }
    }

    pub async fn foreground(
        self: &Arc<Self>,
    ) -> Result<ForegroundPermit, tokio::sync::AcquireError> {
        self.foreground.send_modify(|count| *count += 1);
        let intent = ForegroundIntent(self.clone());
        let permit = self.permits.clone().acquire_owned().await?;
        Ok(ForegroundPermit {
            _permit: permit,
            _intent: intent,
        })
    }

    pub async fn background(&self) -> Result<OwnedSemaphorePermit, tokio::sync::AcquireError> {
        let mut foreground = self.foreground.subscribe();
        loop {
            let _ = foreground.wait_for(|count| *count == 0).await;
            let permit = self
                .permits
                .clone()
                .acquire_many_owned(FOREGROUND_SLOTS)
                .await?;
            if *foreground.borrow() == 0 {
                return Ok(permit);
            }
            drop(permit);
        }
    }

    pub async fn foreground_requested(&self) {
        let mut foreground = self.foreground.subscribe();
        let _ = foreground.wait_for(|count| *count > 0).await;
    }
}

pub struct ForegroundPermit {
    _permit: OwnedSemaphorePermit,
    _intent: ForegroundIntent,
}

struct ForegroundIntent(Arc<InferenceGate>);

impl Drop for ForegroundIntent {
    fn drop(&mut self) {
        self.0.foreground.send_modify(|count| *count -= 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn foreground_intent_is_visible_before_inference_slot_is_available() {
        let gate = Arc::new(InferenceGate::new());
        let background = gate.background().await.unwrap();
        let foreground = gate.clone();
        let task = tokio::spawn(async move { foreground.foreground().await.unwrap() });
        tokio::time::timeout(
            std::time::Duration::from_secs(1),
            gate.foreground_requested(),
        )
        .await
        .unwrap();
        drop(background);
        let permit = task.await.unwrap();
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(10), gate.background())
                .await
                .is_err()
        );
        drop(permit);
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(1), gate.background())
                .await
                .is_ok()
        );
    }
}
