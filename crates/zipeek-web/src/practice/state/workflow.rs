use crate::practice::loader::PreparedPractice;
use std::rc::Rc;
use yew::Reducible;
use zipeek_core::practice::{ExerciseVariant, ParsedPracticeQuery};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PracticeRequest {
    pub variant: ExerciseVariant,
    pub query: ParsedPracticeQuery,
    pub attempt: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PracticeStatus {
    Loading,
    Ready(Rc<PreparedPractice>),
    Failed(String),
    InsufficientPool,
}

#[derive(Clone, PartialEq)]
pub(crate) struct PracticeState {
    pub request: PracticeRequest,
    pub status: PracticeStatus,
}

pub(crate) enum PracticeAction {
    Begin(PracticeRequest),
    Finished(PracticeRequest, PracticeStatus),
}

impl Reducible for PracticeState {
    type Action = PracticeAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            PracticeAction::Begin(request) => Self {
                request,
                status: PracticeStatus::Loading,
            }
            .into(),
            PracticeAction::Finished(request, status)
                if request == self.request && self.status == PracticeStatus::Loading =>
            {
                Self { request, status }.into()
            }
            _ => self,
        }
    }
}

