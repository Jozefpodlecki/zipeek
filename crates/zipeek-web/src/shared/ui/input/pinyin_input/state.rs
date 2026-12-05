use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct PickerState {
    pub focused: bool,
    pub composing: bool,
    pub dismissed: bool,
    pub caret: u32,
    pub active: Option<usize>,
}

pub enum PickerAction {
    Focus(u32),
    Edit(u32),
    Blur,
    Composition(bool),
    Dismiss,
    Navigate(usize),
}

impl Reducible for PickerState {
    type Action = PickerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            PickerAction::Focus(caret) => {
                next.focused = true;
                next.caret = caret;
                next.dismissed = false;
                next.active = None;
            }
            PickerAction::Edit(caret) => {
                next.caret = caret;
                next.dismissed = false;
                next.active = None;
            }
            PickerAction::Blur => {
                next.focused = false;
                next.active = None;
            }
            PickerAction::Composition(active) => {
                next.composing = active;
                next.active = None;
            }
            PickerAction::Dismiss => {
                next.dismissed = true;
                next.active = None;
            }
            PickerAction::Navigate(index) => next.active = Some(index),
        }
        if *self == next { self } else { Rc::new(next) }
    }
}
