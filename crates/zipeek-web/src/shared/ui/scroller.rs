use crate::platform::browser::use_browser_document;
use web_sys::Document;
use yew::prelude::*;


#[derive(Clone)]
pub struct Scroller {
    document: Document,
}

impl Scroller {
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
    Scroller {
        document: cap_document,
    }
}
