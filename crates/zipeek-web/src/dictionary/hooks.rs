use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;

use zipeek_application::dictionary::FilterCatalogue;
use yew::prelude::*;
use zipeek_services::dictionary::DbError;
pub use zipeek_plugin_web::contexts::dictionary::{use_dictionary_search_scope, use_word_query_service};

use crate::dictionary::browse_controller::BrowseController;

#[hook]
pub fn use_browse() -> BrowseController {
    use_context::<BrowseController>().expect("BrowseProvider must wrap Browse components")
}

#[hook]
pub fn use_filter_catalogue() -> (
    Option<Result<Rc<FilterCatalogue>, Rc<DbError>>>,
    Callback<MouseEvent>,
) {
    let service = use_word_query_service();
    let result = use_state(|| None::<Result<Rc<FilterCatalogue>, Rc<DbError>>>);
    let revision = use_state(|| 0_u64);
    {
        let result = result.clone();
        use_effect_with((service, *revision), move |(service, revision)| {
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            let service = service.clone();
            let retry = *revision > 0;
            result.set(None);
            spawn_local(async move {
                let loaded = service.filter_catalogue(retry).await;
                if pending.get() {
                    result.set(Some(loaded));
                }
            });
            move || alive.set(false)
        });
    }
    let retry = Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)));
    ((*result).clone(), retry)
}
