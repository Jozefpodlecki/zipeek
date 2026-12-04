use super::{Harness, HarnessResult, ScenarioContext, SuiteKind};
use std::{future::Future, pin::Pin};

type CaseFuture = Pin<Box<dyn Future<Output = HarnessResult<()>> + Send>>;

pub struct ScenarioCase {
    name: &'static str,
    run: Box<dyn FnOnce(ScenarioContext) -> CaseFuture + Send>,
}

impl ScenarioCase {
    pub fn new<F, Fut>(name: &'static str, run: F) -> Self
    where
        F: FnOnce(ScenarioContext) -> Fut + Send + 'static,
        Fut: Future<Output = HarnessResult<()>> + Send + 'static,
    {
        Self {
            name,
            run: Box::new(move |context| Box::pin(run(context))),
        }
    }
}

pub async fn run_cases(kind: SuiteKind, cases: Vec<ScenarioCase>) -> HarnessResult<()> {
    let mut harness = Harness::start(kind).await?;
    for case in cases {
        harness.run(case.name, case.run).await?;
    }
    harness.finish().await
}
