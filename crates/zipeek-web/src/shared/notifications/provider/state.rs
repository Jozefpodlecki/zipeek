use std::rc::Rc;
use yew::Reducible;
use zipeek_application::notifications::{Action, NotificationState};

#[derive(Clone, Default, PartialEq)]
pub(super) struct NotificationReducer(pub Rc<NotificationState>);

impl Reducible for NotificationReducer {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let next = self.0.clone().transition(action);
        if Rc::ptr_eq(&self.0, &next) {
            self
        } else {
            Rc::new(Self(next))
        }
    }
}
