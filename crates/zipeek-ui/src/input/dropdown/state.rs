use std::rc::Rc;
use yew::prelude::*;

/// The browser owns actual top-layer visibility. This reducer is the local
/// interaction projection: a closed popup cannot retain an active option.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum DropdownState {
    #[default]
    Closed,
    Open { active: Option<AttrValue> },
}

pub enum DropdownAction {
    Open(Option<AttrValue>),
    Close,
    Highlight(Option<AttrValue>),
    VisibilityChanged(bool),
    RetainEnabled(Vec<AttrValue>),
}

impl DropdownState {
    pub fn expanded(&self) -> bool {
        matches!(self, Self::Open { .. })
    }

    pub fn active(&self) -> Option<&AttrValue> {
        match self {
            Self::Closed => None,
            Self::Open { active } => active.as_ref(),
        }
    }
}

impl Reducible for DropdownState {
    type Action = DropdownAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let next = match action {
            DropdownAction::Open(active) => Self::Open { active },
            DropdownAction::Close | DropdownAction::VisibilityChanged(false) => Self::Closed,
            DropdownAction::VisibilityChanged(true) if !self.expanded() => Self::Open { active: None },
            DropdownAction::Highlight(active) if self.expanded() => Self::Open { active },
            DropdownAction::RetainEnabled(enabled)
                if self.active().is_some_and(|active| !enabled.contains(active)) =>
            {
                Self::Open { active: None }
            }
            _ => return self,
        };
        if *self == next { self } else { Rc::new(next) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dismissal_clears_highlight_and_closed_state_rejects_navigation() {
        let state = Rc::new(DropdownState::default())
            .reduce(DropdownAction::Open(Some("a".into())))
            .reduce(DropdownAction::VisibilityChanged(false))
            .reduce(DropdownAction::Highlight(Some("b".into())));
        assert_eq!(*state, DropdownState::Closed);
        assert_eq!(state.active(), None);
    }

    #[test]
    fn visibility_confirmation_preserves_the_active_option() {
        let state = Rc::new(DropdownState::default())
            .reduce(DropdownAction::Open(Some("a".into())))
            .reduce(DropdownAction::Highlight(Some("b".into())))
            .reduce(DropdownAction::VisibilityChanged(true));
        assert_eq!(state.active(), Some(&AttrValue::from("b")));
    }

    #[test]
    fn removed_or_disabled_options_cannot_remain_active_or_reappear() {
        let state = Rc::new(DropdownState::default())
            .reduce(DropdownAction::Open(Some("a".into())))
            .reduce(DropdownAction::RetainEnabled(vec!["b".into()]))
            .reduce(DropdownAction::RetainEnabled(vec!["a".into(), "b".into()]));
        assert!(state.expanded());
        assert_eq!(state.active(), None);
    }
}
