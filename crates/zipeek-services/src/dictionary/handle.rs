use std::{cell::RefCell, rc::Rc};

use super::{Database, DbError};

#[derive(Clone)]
pub struct Dictionary(Rc<RefCell<Option<Database>>>);

impl Dictionary {
    pub fn database(&self) -> Result<Database, DbError> {
        self.0.borrow().clone().ok_or(DbError::NotReady)
    }

    pub fn new(slot: Rc<RefCell<Option<Database>>>) -> Self {
        Self(slot)
    }
}

impl PartialEq for Dictionary {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
