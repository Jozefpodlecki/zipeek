use yew::prelude::*;

use super::DocumentService;

#[hook]
pub fn use_document_service() -> DocumentService {
    use_context::<DocumentService>().expect("DocumentService provider is required")
}
