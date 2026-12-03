use yew::prelude::*;

use crate::hooks::use_app_environment;
use crate::services::documents::{DocumentError, DocumentService};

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
