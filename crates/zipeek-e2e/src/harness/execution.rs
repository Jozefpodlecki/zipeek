#[cfg(test)]
use crate::e2e_ensure_eq;
use std::{any::Any, future::Future, panic::AssertUnwindSafe, time::Duration};

use futures_util::FutureExt;
use tokio::time::timeout;

use super::HarnessResult;

pub(super) const SCENARIO_TIMEOUT: Duration = Duration::from_secs(600);
pub(super) const PREPARATION_TIMEOUT: Duration = Duration::from_secs(120);
pub(super) const EVIDENCE_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(20);

pub(super) async fn bounded_execution<T>(
    phase: &str,
    budget: Duration,
    operation: impl Future<Output = HarnessResult<T>>,
) -> HarnessResult<T> {
    match timeout(budget, AssertUnwindSafe(operation).catch_unwind()).await {
        Ok(Ok(result)) => result,
        Ok(Err(panic)) => Err(format!("{phase} panicked: {}", panic_message(&*panic)).into()),
        Err(_) => Err(format!("{phase} timed out after {} seconds", budget.as_secs_f64()).into()),
    }
}

fn panic_message(panic: &(dyn Any + Send)) -> &str {
    if let Some(message) = panic.downcast_ref::<String>() {
        message
    } else if let Some(message) = panic.downcast_ref::<&str>() {
        message
    } else {
        "non-string panic payload"
    }
}

pub(super) fn preserve_failure<T>(
    primary: HarnessResult<T>,
    secondary: HarnessResult<()>,
) -> HarnessResult<T> {
    match (primary, secondary) {
        (Err(primary), Err(secondary)) => {
            eprintln!("Additional harness failure: {secondary}");
            Err(primary)
        }
        (Err(primary), Ok(())) => Err(primary),
        (Ok(_), Err(secondary)) => Err(secondary),
        (Ok(value), Ok(())) => Ok(value),
    }
}

#[cfg(test)]
mod tests {
    use std::future;

    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    use super::*;
    use crate::HarnessError;

    struct DropSignal(Arc<AtomicBool>);

    impl Drop for DropSignal {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
        }
    }

    #[tokio::test]
    async fn timeout_drops_the_scenario_future_before_returning() {
        let dropped = Arc::new(AtomicBool::new(false));
        let signal = DropSignal(Arc::clone(&dropped));
        let result = bounded_execution("scenario", Duration::from_millis(10), async move {
            let _signal = signal;
            future::pending::<HarnessResult<()>>().await
        })
        .await;
        assert!(result.unwrap_err().to_string().contains("timed out"));
        assert!(dropped.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn panic_drops_scenario_resources_and_keeps_the_message() {
        let dropped = Arc::new(AtomicBool::new(false));
        let signal = DropSignal(Arc::clone(&dropped));
        let result: HarnessResult<()> =
            bounded_execution("scenario", Duration::from_secs(1), async move {
                let _signal = signal;
                panic!("deliberate scenario panic");
            })
            .await;
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("deliberate scenario panic")
        );
        assert!(dropped.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn assertion_errors_keep_their_type_and_success_keeps_its_value() {
        let result: HarnessResult<()> =
            bounded_execution("scenario", Duration::from_secs(1), async {
                e2e_ensure_eq!(1, 2, "original failure");
                Ok(())
            })
            .await;
        assert!(matches!(result, Err(HarnessError::Assertion(_))));
        assert_eq!(
            bounded_execution("scenario", Duration::from_secs(1), async { Ok(7) })
                .await
                .unwrap(),
            7
        );
    }

    #[test]
    fn reporting_failure_never_replaces_the_primary_assertion() {
        let result: HarnessResult<()> =
            preserve_failure(Err("original assertion".into()), Err("disk full".into()));
        assert_eq!(result.unwrap_err().to_string(), "original assertion");
        assert!(preserve_failure(Ok(()), Err("disk full".into())).is_err());
    }
}
