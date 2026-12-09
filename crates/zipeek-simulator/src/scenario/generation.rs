use std::future::Future;
use chrono::{DateTime, Utc};

use crate::cancellation::CancellationToken;
use crate::error::ScenarioBuildError;
use crate::reporting::project_recognition;
use super::{AdvanceOptions, Scenario, ScenarioBuilder, ScenarioConfiguration};

pub fn generate(
    configuration: ScenarioConfiguration,
    end: DateTime<Utc>,
) -> Result<Scenario, ScenarioBuildError> {
    let mut builder = ScenarioBuilder::new(configuration, end)?;
    let cancellation = CancellationToken::default();
    while !builder
        .advance(
            &cancellation,
            AdvanceOptions {
                operation_budget: 256,
            },
        )?
        .finished
    {}
    builder.finish()
}

pub fn verify(scenario: &Scenario) -> Result<(), ScenarioBuildError> {
    project_recognition(scenario).map(|_| ())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationOperation {
    Setup,
    Advance,
    Finalize,
}

/// The caller observes progress and may measure each bounded operation without
/// introducing a platform clock or UI dependency into scenario generation.
pub trait GenerationObserver {
    fn measure<T>(&self, operation: GenerationOperation, work: impl FnOnce() -> T) -> T;
    fn progressed(&self, percentage: usize, completed: usize, total: usize);
}

pub async fn generate_scenario<O, Y, F>(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    progress_ceiling: usize,
    cancellation: &CancellationToken,
    observer: &O,
    mut yield_control: Y,
) -> Result<Scenario, ScenarioBuildError>
where
    O: GenerationObserver,
    Y: FnMut() -> F,
    F: Future<Output = ()>,
{
    let mut builder = observer.measure(GenerationOperation::Setup, || {
        ScenarioBuilder::new(configuration, end_at)
    })?;
    let mut reported = 0;
    loop {
        cancellation.ensure_not_cancelled()?;
        let report = observer.measure(GenerationOperation::Advance, || {
            builder.advance(cancellation, AdvanceOptions::default())
        })?;
        let percentage = report.percentage(progress_ceiling).min(progress_ceiling);
        if percentage != reported {
            reported = percentage;
            observer.progressed(percentage, report.completed_work, report.total_work);
        }
        yield_control().await;
        if report.finished {
            break;
        }
    }
    cancellation.ensure_not_cancelled()?;
    let scenario = observer.measure(GenerationOperation::Finalize, || builder.finish())?;
    cancellation.ensure_not_cancelled()?;
    Ok(scenario)
}
