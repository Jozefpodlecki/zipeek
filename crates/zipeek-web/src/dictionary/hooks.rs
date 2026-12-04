use super::WordQueryService;
use yew::prelude::*;

use crate::dictionary::browse_controller::BrowseController;

#[hook]
pub fn use_browse() -> BrowseController {
    use_context::<BrowseController>().expect("BrowseProvider must wrap Browse components")
}

#[hook]
pub fn use_word_query_service() -> WordQueryService {
    use_context::<WordQueryService>().expect("WordQueryService requires a ready DatabaseBoundary")
}
