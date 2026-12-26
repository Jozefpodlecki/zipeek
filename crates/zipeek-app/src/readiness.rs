use serde::Serialize;
use thiserror::Error;
use tokio::sync::watch::{Sender, channel};

#[derive(Clone, Debug, PartialEq, Eq)]
enum HostStatus {
    Initializing,
    Ready,
    Failed(String),
}

#[derive(Debug, Error, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum HostReadinessError {
    #[error("Native host initialization failed: {0}")]
    HostInitializationFailed(String),
    #[error("Native host readiness channel closed")]
    HostReadinessClosed,
}

pub struct HostReadiness(Sender<HostStatus>);

impl Default for HostReadiness {
    fn default() -> Self {
        let (sender, _) = channel(HostStatus::Initializing);
        Self(sender)
    }
}

impl HostReadiness {
    pub fn ready(&self) {
        self.finish(HostStatus::Ready);
    }

    pub fn fail(&self, error: String) {
        self.finish(HostStatus::Failed(error));
    }

    fn finish(&self, status: HostStatus) {
        self.0.send_if_modified(|current| {
            if *current != HostStatus::Initializing {
                return false;
            }
            *current = status;
            true
        });
    }

    pub async fn wait(&self) -> Result<(), HostReadinessError> {
        let mut receiver = self.0.subscribe();
        loop {
            let status = receiver.borrow_and_update().clone();
            match status {
                HostStatus::Initializing => {
                    receiver
                        .changed()
                        .await
                        .map_err(|_| HostReadinessError::HostReadinessClosed)?;
                }
                HostStatus::Ready => return Ok(()),
                HostStatus::Failed(error) => {
                    return Err(HostReadinessError::HostInitializationFailed(error));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn ready_before_subscription_is_retained() {
        let readiness = HostReadiness::default();
        readiness.ready();
        readiness.fail("late failure".into());
        assert_eq!(
            timeout(Duration::from_secs(1), readiness.wait())
                .await
                .unwrap(),
            Ok(())
        );
    }

    #[tokio::test]
    async fn failure_before_subscription_is_retained() {
        let readiness = HostReadiness::default();
        readiness.fail("setup failed".into());
        readiness.ready();
        assert_eq!(
            timeout(Duration::from_secs(1), readiness.wait())
                .await
                .unwrap(),
            Err(HostReadinessError::HostInitializationFailed(
                "setup failed".into()
            ))
        );
    }

    #[tokio::test]
    async fn concurrent_waiters_observe_the_same_completion() {
        let readiness = HostReadiness::default();
        let (first, second, ()) = timeout(Duration::from_secs(1), async {
            tokio::join!(
                biased;
                readiness.wait(),
                readiness.wait(),
                async { readiness.ready() },
            )
        })
        .await
        .unwrap();
        assert_eq!(first, Ok(()));
        assert_eq!(second, Ok(()));
        assert_eq!(readiness.wait().await, Ok(()));
    }

    #[tokio::test]
    async fn concurrent_waiters_observe_failure() {
        let readiness = HostReadiness::default();
        let (first, second, ()) = timeout(Duration::from_secs(1), async {
            tokio::join!(
                biased;
                readiness.wait(),
                readiness.wait(),
                async { readiness.fail("setup failed".into()) },
            )
        })
        .await
        .unwrap();
        let expected = Err(HostReadinessError::HostInitializationFailed(
            "setup failed".into(),
        ));
        assert_eq!(first, expected);
        assert_eq!(second, expected);
    }
}
