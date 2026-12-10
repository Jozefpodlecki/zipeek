#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpotState {
    pub selected: Option<usize>,
    pub replacement: String,
    pub checked: bool,
    pub composing: bool,
}

pub enum SpotAction {
    Reset,
    Select(usize),
    Edit(String),
    Composition(bool),
    Check { repair_required: bool },
}

impl SpotState {
    pub fn can_check(&self, repair_required: bool) -> bool {
        self.selected.is_some()
            && (!repair_required || !self.replacement.trim().is_empty())
            && !self.composing
    }

    pub fn apply(&mut self, action: SpotAction) {
        match action {
            SpotAction::Reset => *self = Self::default(),
            SpotAction::Select(index) if !self.checked => self.selected = Some(index),
            SpotAction::Edit(value) if !self.checked => self.replacement = value,
            SpotAction::Composition(composing) => self.composing = composing,
            SpotAction::Check { repair_required } if self.can_check(repair_required) => {
                self.checked = true
            }
            _ => {}
        }
    }
}
