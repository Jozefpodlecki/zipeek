use crate::platform::browser::{use_browser_document, use_browser_window};
use web_sys::{Document, Window};
use yew::prelude::*;


#[derive(Clone)]
pub struct Scroller {
    document: Document,
    window: Window,
}

impl Scroller {
    pub fn to_top(&self) {
        self.window.scroll_to_with_x_and_y(0.0, 0.0);
    }

    pub fn to_id(&self, id: &str) -> bool {
        let Some(element) = self.document.get_element_by_id(id) else {
            return false;
        };
        element.scroll_into_view();
        true
    }
}

#[hook]
pub fn use_scroller() -> Scroller {
    let cap_document = use_browser_document();
    let window = use_browser_window();
    Scroller {
        document: cap_document,
        window,
    }
}
