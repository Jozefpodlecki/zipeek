use std::collections::HashMap;

use yew::hook;
use yew_router::prelude::use_location;

#[hook]
pub(crate) fn use_query_params() -> HashMap<String, String> {
    use_location()
        .and_then(|location| location.query::<HashMap<String, String>>().ok())
        .unwrap_or_default()
}
