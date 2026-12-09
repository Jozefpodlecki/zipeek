use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Revision(pub u64);

impl Reducible for Revision {
    type Action = ();

    fn reduce(self: Rc<Self>, (): ()) -> Rc<Self> {
        Rc::new(Self(self.0.wrapping_add(1)))
    }
}
