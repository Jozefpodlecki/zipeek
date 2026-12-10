use std::rc::Rc;
use yew::Reducible;

use super::state::{Action, State};

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        self.transition(action)
    }
}
