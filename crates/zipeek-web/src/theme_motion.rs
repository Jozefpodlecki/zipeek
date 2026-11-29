use std::{cell::RefCell, rc::Rc};

use gloo::timers::callback::Timeout;
use web_sys::Document;

pub(crate) type ThemeTransitionTimer = Rc<RefCell<Option<Timeout>>>;

pub(crate) fn begin_theme_transition(document: &Document, timer: &ThemeTransitionTimer) {
    let Some(root) = document.document_element() else {
        return;
    };
    if let Err(error) = root.set_attribute("data-theme-transition", "") {
        log::warn!("Could not start theme transition: {error:?}");
        return;
    }
    let timeout = Timeout::new(320, move || {
        let _ = root.remove_attribute("data-theme-transition");
    });
    *timer.borrow_mut() = Some(timeout);
}
