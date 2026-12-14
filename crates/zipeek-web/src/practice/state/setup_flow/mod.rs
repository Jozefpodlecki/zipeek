use std::{ops::{Deref, DerefMut}, rc::Rc};

use yew::Reducible;
use zipeek_application::practice::setup_flow as domain;
pub use domain::{ExerciseStage, PracticeRouteSource, PracticeSetupAction};

#[derive(Clone, PartialEq)]
pub struct PracticeSetupFlow(domain::PracticeSetupFlow);

impl PracticeSetupFlow {
    pub fn with_source(source: Option<PracticeRouteSource>) -> Self {
        Self(domain::PracticeSetupFlow::with_source(source))
    }
}

impl Deref for PracticeSetupFlow {
    type Target = domain::PracticeSetupFlow;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PracticeSetupFlow {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Reducible for PracticeSetupFlow {
    type Action = PracticeSetupAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Ok(next) if next != self.0 => Rc::new(Self(next)),
            Ok(_) => self,
            Err(error) => {
                log::error!("Could not update practice setup: {error:?}");
                self
            }
        }
    }
}
