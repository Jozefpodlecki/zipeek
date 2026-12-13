use super::{
    Adb, AndroidConfig, AndroidDevice, AndroidSession,
    appium::AppiumServer,
    evidence,
    report::{Phase, ScenarioReport, SuiteReport},
};
use crate::harness::{
    HarnessResult, artifacts,
    execution::{bounded_execution, preserve_failure},
};
use std::{future::Future, path::PathBuf, pin::Pin, time::Duration};
use tokio::fs;

pub struct AndroidHarness {
    pub artifacts: PathBuf,
    pub device: AndroidDevice,
    config: AndroidConfig,
    server: AppiumServer,
    report: SuiteReport,
}

impl AndroidHarness {
    pub async fn start(config: AndroidConfig) -> HarnessResult<Self> {
        let artifacts = artifacts::run_directory("android")?;
        println!("Android E2E artifacts: {}", artifacts.display());
        let setup = async {
            let device = Adb::discover()?.select(config.serial.as_deref()).await?;
            if !device.installed().await? {
                return Err("Zipeek is not installed; run cargo make android-dev".into());
            }
            device.launch().await?;
            device.debug_webview().await?;
            fs::write(artifacts.join("device.txt"), device.serial()).await?;
            let server = AppiumServer::start(&config, &artifacts).await?;
            Ok((device, server))
        }
        .await;
        match setup {
            Ok((device, server)) => Ok(Self {
                artifacts,
                device,
                config,
                server,
                report: SuiteReport::default(),
            }),
            Err(error) => {
                let mut report = SuiteReport::default();
                report.startup_failure(&error);
                preserve_failure(Err(error), report.write(&artifacts).await)
            }
        }
    }

    pub async fn run<F>(&mut self, name: &str, scenario: F) -> HarnessResult<()>
    where
        F: for<'a> FnOnce(
            &'a mut AndroidSession,
        ) -> Pin<Box<dyn Future<Output = HarnessResult<()>> + Send + 'a>>,
    {
        if !artifacts::valid_artifact_name(name) {
            return Err("Invalid Android scenario name".into());
        }
        let directory = self.artifacts.join(name);
        fs::create_dir(&directory).await?;
        let mut report = ScenarioReport::new(name);
        let mut session =
            match AndroidSession::connect(&self.config, self.device.clone(), &directory).await {
                Ok(session) => {
                    report.record(Phase::Session, &Ok(()));
                    session
                }
                Err(error) => {
                    report.record(Phase::Session, &Err(error));
                    let evidence = bounded_execution(
                        "Android startup evidence",
                        Duration::from_secs(60),
                        evidence::capture_device(&self.device, &directory),
                    )
                    .await;
                    report.record(Phase::Evidence, &evidence);
                    return self.record(name, report).await;
                }
            };
        let recording = bounded_execution(
            "Android recording start",
            Duration::from_secs(30),
            session.start_recording(),
        )
        .await;
        report.record(Phase::RecordingStart, &recording);
        if recording.is_ok() {
            let execution = bounded_execution(
                "Android scenario",
                Duration::from_secs(180),
                scenario(&mut session),
            )
            .await;
            report.record(Phase::Scenario, &execution);
        }
        let evidence = bounded_execution(
            "Android evidence",
            Duration::from_secs(60),
            session.evidence(),
        )
        .await;
        report.record(Phase::Evidence, &evidence);
        let recording = bounded_execution(
            "Android recording stop",
            Duration::from_secs(40),
            session.stop_recording(),
        )
        .await;
        report.record(Phase::RecordingStop, &recording);
        let shutdown = bounded_execution(
            "Android session shutdown",
            Duration::from_secs(30),
            session.close(),
        )
        .await;
        report.record(Phase::Shutdown, &shutdown);
        self.record(name, report).await
    }

    async fn record(&mut self, name: &str, report: ScenarioReport) -> HarnessResult<()> {
        println!(
            "Android {name}: {}",
            report.failure().unwrap_or(if report.passed() {
                "passed"
            } else {
                "incomplete"
            })
        );
        let write = report.write(&self.artifacts.join(name)).await;
        self.report.push(report);
        if let Err(error) = write {
            eprintln!("Android scenario report failed: {error}");
            self.report.startup_failure(&error);
        }
        self.report.write(&self.artifacts).await
    }

    pub async fn finish(mut self) -> HarnessResult<()> {
        let shutdown = self.server.stop();
        if let Err(error) = &shutdown {
            self.report.startup_failure(error);
        }
        let write = self.report.write(&self.artifacts).await;
        let result = if self.report.passed() {
            Ok(())
        } else {
            Err(format!("Android E2E failed; {}", self.artifacts.display()).into())
        };
        preserve_failure(preserve_failure(result, shutdown), write)
    }
}
