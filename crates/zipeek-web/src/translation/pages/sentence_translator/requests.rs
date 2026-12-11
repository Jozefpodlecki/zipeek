use zipeek_application::operations::{RequestScope, RequestTicket};
use yew::prelude::*;

use crate::shared::request_lifecycle::use_request_scope;

#[derive(Clone)]
pub struct TranslatorRequests {
    translation: RequestScope,
    copy: RequestScope,
}

impl TranslatorRequests {
    pub fn invalidate(&self) {
        self.translation.invalidate();
        self.copy.invalidate();
    }

    pub fn begin_translation(&self) -> Option<RequestTicket> {
        let ticket = self.translation.try_begin()?;
        self.copy.invalidate();
        Some(ticket)
    }

    pub fn begin_copy(&self) -> RequestTicket {
        self.copy.begin()
    }
}

#[hook]
pub fn use_translator_requests() -> TranslatorRequests {
    let translation = use_request_scope();
    let copy = use_request_scope();
    TranslatorRequests { translation, copy }
}
