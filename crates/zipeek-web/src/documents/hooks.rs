use crate::platform::browser::use_browser_document;
use yew::prelude::*;

use crate::documents::service::DocumentError;
use crate::documents::service::DocumentService;

#[hook]
pub fn use_document_service() -> Result<DocumentService, DocumentError> {
    let cap_document = use_browser_document();
    let base = cap_document.base_uri().ok().flatten();
    let service = use_memo(base, |base| {
        let base = base.as_deref().ok_or(DocumentError::MissingBase)?;
        DocumentService::new(base)
    });
    (*service).clone()
}
