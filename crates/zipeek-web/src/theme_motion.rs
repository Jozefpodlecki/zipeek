use std::{cell::RefCell, rc::Rc};

use gloo::timers::callback::Timeout;
use zipeek_browser::document::BrowserDocument;

pub(crate) type ThemeTransitionTimer = Rc<RefCell<Option<Timeout>>>;

pub(crate) fn begin_theme_transition(document: &BrowserDocument, timer: &ThemeTransitionTimer) {
    let root = document.root().clone();
    if let Err(error) = root.set_attribute("data-theme-transition", "") {
        log::warn!("Could not start theme transition: {error:?}");
        return;
    }
    let timeout = Timeout::new(320, move || {
        let _ = root.remove_attribute("data-theme-transition");
    });
    *timer.borrow_mut() = Some(timeout);
}
