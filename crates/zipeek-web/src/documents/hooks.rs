use yew::prelude::*;

use crate::app::hooks::use_app_environment;
use crate::documents::service::DocumentError;
use crate::documents::service::DocumentService;

#[hook]
pub fn use_document_service() -> Result<DocumentService, DocumentError> {
    let environment = use_app_environment();
    let base = environment.document.base_uri().ok().flatten();
    let service = use_memo(base, |base| {
        let base = base.as_deref().ok_or(DocumentError::MissingBase)?;
        DocumentService::new(base)
    });
    (*service).clone()
}
