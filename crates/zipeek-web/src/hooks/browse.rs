use yew::prelude::*;

use crate::components::providers::browse_controller::BrowseController;

#[hook]
pub(crate) fn use_browse() -> BrowseController {
    use_context::<BrowseController>().expect("BrowseProvider must wrap Browse components")
}
