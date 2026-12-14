use std::rc::Rc;
use yew::Reducible;
use zipeek_db::resource_settings::{DatabaseResourceSettings, DatabaseResourceStatus, ResourceBudget, SearchPlanMode};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DatabaseKind {
    Dictionary,
    Personal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BudgetEdit {
    Memory(u32),
    Threads(u32),
    Spill(u32),
}

impl BudgetEdit {
    fn apply(self, budget: &mut ResourceBudget) {
        match self {
            Self::Memory(value) => budget.memory_mib = value,
            Self::Threads(value) => budget.threads = value,
            Self::Spill(value) => budget.spill_mib = value,
        }
    }
}

pub enum Action {
    Loaded(Result<DatabaseResourceStatus, String>),
    Load,
    Budget(DatabaseKind, BudgetEdit),
    Profile(bool),
    Trace(bool),
    PlanMode(SearchPlanMode),
    Restore,
    Saving,
    Saved(Result<DatabaseResourceStatus, String>),
}

#[derive(Clone)]
pub struct Draft {
    status: DatabaseResourceStatus,
    settings: DatabaseResourceSettings,
    saving: bool,
    error: Option<String>,
}

impl Draft {
    fn new(status: DatabaseResourceStatus) -> Self {
        Self {
            settings: status.saved,
            status,
            saving: false,
            error: None,
        }
    }

    pub fn settings(&self) -> DatabaseResourceSettings {
        self.settings
    }
    pub fn status(&self) -> DatabaseResourceStatus {
        self.status
    }
    pub fn saving(&self) -> bool {
        self.saving
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn dirty(&self) -> bool {
        self.settings != self.status.saved || self.status.recovery_required
    }
    pub fn can_save(&self) -> bool {
        !self.saving && self.dirty() && self.status.limits.validate(self.settings).is_ok()
    }
}

#[derive(Clone)]
pub enum View {
    Loading,
    Failed(String),
    Ready(Draft),
}

impl Reducible for View {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let next = match action {
            Action::Load => Self::Loading,
            Action::Loaded(Ok(status)) | Action::Saved(Ok(status)) => Self::Ready(Draft::new(status)),
            Action::Loaded(Err(error)) => Self::Failed(error),
            action => {
                let Self::Ready(mut draft) = self.as_ref().clone() else {
                    return self;
                };
                match action {
                    Action::Saved(Err(error)) => {
                        draft.saving = false;
                        draft.error = Some(error);
                    }
                    Action::Saving if draft.can_save() => {
                        draft.saving = true;
                        draft.error = None;
                    }
                    _ if draft.saving => return self,
                    Action::Budget(kind, edit) => {
                        let budget = match kind {
                            DatabaseKind::Dictionary => &mut draft.settings.dictionary,
                            DatabaseKind::Personal => &mut draft.settings.personal,
                        };
                        edit.apply(budget);
                        draft.error = None;
                    }
                    Action::Profile(value) => {
                        draft.settings.profile = value;
                        draft.error = None;
                    }
                    Action::Trace(value) => {
                        draft.settings.trace = value;
                        draft.error = None;
                    }
                    Action::PlanMode(value) => {
                        draft.settings.search_plan_mode = value;
                        draft.error = None;
                    }
                    Action::Restore => {
                        draft.settings = draft.status.defaults;
                        draft.error = None;
                    }
                    _ => return self,
                }
                Self::Ready(draft)
            }
        };
        Rc::new(next)
    }
}
