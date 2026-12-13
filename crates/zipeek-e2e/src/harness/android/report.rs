use crate::harness::HarnessResult;
use serde::Serialize;
use std::path::Path;
use tokio::fs;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Session,
    RecordingStart,
    Scenario,
    Evidence,
    RecordingStop,
    Shutdown,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Outcome {
    NotRun,
    Passed,
    Failed { error: String },
}

#[derive(Debug, Serialize)]
struct PhaseReport {
    phase: Phase,
    #[serde(flatten)]
    outcome: Outcome,
}

#[derive(Debug)]
pub struct ScenarioReport {
    name: String,
    phases: Vec<PhaseReport>,
}

#[derive(Serialize)]
struct ScenarioManifest<'a> {
    schema: &'static str,
    name: &'a str,
    passed: bool,
    failure: Option<&'a str>,
    phases: &'a [PhaseReport],
}

impl ScenarioReport {
    pub fn new(name: &str) -> Self {
        let phases = [
            Phase::Session,
            Phase::RecordingStart,
            Phase::Scenario,
            Phase::Evidence,
            Phase::RecordingStop,
            Phase::Shutdown,
        ];
        Self {
            name: name.to_owned(),
            phases: phases
                .into_iter()
                .map(|phase| PhaseReport {
                    phase,
                    outcome: Outcome::NotRun,
                })
                .collect(),
        }
    }

    pub fn record(&mut self, phase: Phase, result: &HarnessResult<()>) {
        if let Some(report) = self.phases.iter_mut().find(|report| report.phase == phase) {
            report.outcome = match result {
                Ok(()) => Outcome::Passed,
                Err(error) => Outcome::Failed {
                    error: error.to_string(),
                },
            };
        }
    }

    pub fn passed(&self) -> bool {
        self.phases
            .iter()
            .all(|report| report.outcome == Outcome::Passed)
    }

    pub fn failure(&self) -> Option<&str> {
        self.phases.iter().find_map(|report| match &report.outcome {
            Outcome::Failed { error } => Some(error.as_str()),
            _ => None,
        })
    }

    fn manifest(&self) -> ScenarioManifest<'_> {
        ScenarioManifest {
            schema: "zipeek-android-scenario-v1",
            name: &self.name,
            passed: self.passed(),
            failure: self.failure(),
            phases: &self.phases,
        }
    }

    pub async fn write(&self, directory: &Path) -> HarnessResult<()> {
        let bytes =
            serde_json::to_vec_pretty(&self.manifest()).map_err(|error| error.to_string())?;
        fs::write(directory.join("scenario.json"), bytes).await?;
        let mut feedback = format!(
            "# Android E2E: {}\n\nPassed: {}\n\n",
            self.name,
            self.passed()
        );
        for report in &self.phases {
            feedback.push_str(&format!("- {:?}: {:?}\n", report.phase, report.outcome));
        }
        fs::write(directory.join("agent-feedback.md"), feedback).await?;
        Ok(())
    }
}

#[derive(Default)]
pub struct SuiteReport {
    scenarios: Vec<ScenarioReport>,
    infrastructure_failures: Vec<String>,
}

impl SuiteReport {
    pub fn push(&mut self, scenario: ScenarioReport) {
        self.scenarios.push(scenario);
    }

    pub fn startup_failure(&mut self, error: &impl ToString) {
        self.infrastructure_failures.push(error.to_string());
    }

    pub fn passed(&self) -> bool {
        self.infrastructure_failures.is_empty()
            && !self.scenarios.is_empty()
            && self.scenarios.iter().all(ScenarioReport::passed)
    }

    pub async fn write(&self, directory: &Path) -> HarnessResult<()> {
        let passed = self
            .scenarios
            .iter()
            .filter(|report| report.passed())
            .count();
        let scenarios: Vec<_> = self
            .scenarios
            .iter()
            .map(ScenarioReport::manifest)
            .collect();
        let manifest = serde_json::json!({
            "schema": "zipeek-android-suite-v1", "platform": "android",
            "passed": passed, "failed": self.scenarios.len() - passed,
            "infrastructure_failures": self.infrastructure_failures, "scenarios": scenarios
        });
        fs::write(
            directory.join("suite.json"),
            serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?,
        )
        .await?;
        fs::write(
            directory.join("summary.txt"),
            format!(
                "Android: {passed} passed, {} failed, {} infrastructure failures",
                self.scenarios.len() - passed,
                self.infrastructure_failures.len()
            ),
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secondary_failures_survive_and_do_not_replace_the_scenario_failure() {
        let mut report = ScenarioReport::new("failure-order");
        report.record(Phase::Session, &Ok(()));
        report.record(Phase::RecordingStart, &Ok(()));
        report.record(Phase::Scenario, &Err("dictionary query failed".into()));
        report.record(Phase::Evidence, &Err("logcat unavailable".into()));
        report.record(Phase::RecordingStop, &Err("video unavailable".into()));
        report.record(Phase::Shutdown, &Err("session close failed".into()));
        assert_eq!(report.failure(), Some("dictionary query failed"));
        let manifest = serde_json::to_value(report.manifest()).unwrap();
        assert_eq!(manifest["phases"][3]["error"], "logcat unavailable");
        assert_eq!(manifest["phases"][4]["error"], "video unavailable");
        assert_eq!(manifest["phases"][5]["error"], "session close failed");
        assert!(!report.passed());
    }

    #[test]
    fn incomplete_execution_never_counts_as_a_pass() {
        let mut report = ScenarioReport::new("not-run");
        report.record(Phase::Session, &Ok(()));
        assert!(!report.passed());
        let mut suite = SuiteReport::default();
        assert!(!suite.passed());
        suite.push(report);
        assert!(!suite.passed());
        let mut success = ScenarioReport::new("success");
        for phase in [
            Phase::Session,
            Phase::RecordingStart,
            Phase::Scenario,
            Phase::Evidence,
            Phase::RecordingStop,
            Phase::Shutdown,
        ] {
            success.record(phase, &Ok(()));
        }
        assert!(success.passed());
    }
}
