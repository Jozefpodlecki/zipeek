use crate::{
    HarnessResult, harness::dom::DomSession, js_scripts::harness::SCENARIO_WAIT_FOR_DATABASE_01,
};
use std::time::Duration;
use tokio::time::{Instant, sleep};

pub async fn enter_application(driver: &impl DomSession) -> HarnessResult<()> {
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        let state = driver
            .script(
                include_str!("../../fixtures/browser_probes/harness/application_entry.js"),
                vec![],
            )
            .await?;
        if state["boundary"] == true {
            return Ok(());
        }
        if state["failed"] == true {
            return Err("Dictionary failed before onboarding; inspect application logcat".into());
        }
        if state["finish"] == true {
            driver.click_css("[data-onboarding-finish]:enabled").await?;
        } else if state["enter"] == true {
            driver.click_css("[data-welcome-enter]:enabled").await?;
        }
        if Instant::now() >= deadline {
            return Err(format!("Application entry timed out: {state}").into());
        }
        sleep(Duration::from_millis(250)).await;
    }
}

pub async fn wait_ready(driver: &impl DomSession) -> HarnessResult<()> {
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        let snapshot = driver.script(SCENARIO_WAIT_FOR_DATABASE_01, vec![]).await?;
        let states = snapshot
            .as_array()
            .ok_or("Database readiness probe must return an array")?;
        if states.len() > 1 {
            return Err(format!("Ambiguous database readiness: {snapshot}").into());
        }
        if let Some(state) = states.first() {
            match state["state"].as_str() {
                Some("ready") => return Ok(()),
                Some("error" | "failed") => {
                    return Err(format!("Database startup failed: {snapshot}").into());
                }
                _ => {}
            }
        }
        if Instant::now() >= deadline {
            return Err(format!("Database readiness timed out: {snapshot}").into());
        }
        sleep(Duration::from_millis(250)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    struct Snapshot(Value);

    impl DomSession for Snapshot {
        async fn script(&self, _: &str, _: Vec<Value>) -> HarnessResult<Value> {
            Ok(self.0.clone())
        }
        async fn fill(&self, _: &str, _: &str) -> HarnessResult<()> {
            Err("Unexpected text entry".into())
        }
        async fn click_css(&self, _: &str) -> HarnessResult<()> {
            Err("Unexpected click".into())
        }
    }

    #[tokio::test]
    async fn readiness_rejects_failure_and_ambiguous_boundaries() {
        let failure =
            Snapshot(json!([{"state":"failed", "message":"Missing DuckDB JSON extension"}]));
        assert!(
            wait_ready(&failure)
                .await
                .unwrap_err()
                .to_string()
                .contains("JSON extension")
        );
        let ambiguous = Snapshot(json!([{"state":"ready"}, {"state":"loading"}]));
        assert!(
            wait_ready(&ambiguous)
                .await
                .unwrap_err()
                .to_string()
                .contains("Ambiguous")
        );
        assert!(
            wait_ready(&Snapshot(json!([{"state":"ready"}])))
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn entry_reports_dictionary_failure_before_onboarding() {
        let failure = Snapshot(json!({"failed":true, "boundary":false}));
        assert!(
            enter_application(&failure)
                .await
                .unwrap_err()
                .to_string()
                .contains("before onboarding")
        );
        assert!(
            enter_application(&Snapshot(json!({"boundary":true})))
                .await
                .is_ok()
        );
    }
}
