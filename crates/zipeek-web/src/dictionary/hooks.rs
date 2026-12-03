use yew::prelude::*;

use crate::dictionary::browse_controller::BrowseController;

#[hook]
pub(super) fn use_browse() -> BrowseController {
    use_context::<BrowseController>().expect("BrowseProvider must wrap Browse components")
}
