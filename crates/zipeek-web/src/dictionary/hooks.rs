use std::{cell::Cell, rc::Rc};
use uuid::Uuid;
use wasm_bindgen_futures::spawn_local;

use super::WordQueryService;
use zipeek_application::dictionary::FilterCatalogue;
use yew::prelude::*;
use zipeek_db::contracts::DictionaryRequestIdentity;
use zipeek_services::dictionary::DbError;

use crate::dictionary::browse_controller::BrowseController;

#[hook]
pub fn use_browse() -> BrowseController {
    use_context::<BrowseController>().expect("BrowseProvider must wrap Browse components")
}

#[hook]
pub fn use_word_query_service() -> WordQueryService {
    use_context::<WordQueryService>().expect("WordQueryService requires a ready DatabaseBoundary")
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

/// A mounted interactive search owns its scope; effects within it receive successive generations.
pub struct DictionarySearchScope {
    id: String,
    generation: Cell<u64>,
}

impl DictionarySearchScope {
    pub fn begin(&self, service: &WordQueryService) -> DictionarySearchRequest {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let identity = DictionaryRequestIdentity { scope: self.id.clone(), generation };
        DictionarySearchRequest {
            queries: service.with_search_scope(identity.clone()),
            identity,
        }
    }
}

/// Retained by the effect, not the asynchronous query. Dropping an IPC promise alone
/// does not cancel native work, so cleanup explicitly notifies the host.
pub struct DictionarySearchRequest {
    queries: WordQueryService,
    identity: DictionaryRequestIdentity,
}

impl DictionarySearchRequest {
    pub fn queries(&self) -> WordQueryService {
        self.queries.clone()
    }
}

impl Drop for DictionarySearchRequest {
    fn drop(&mut self) {
        let queries = self.queries.clone();
        let identity = self.identity.clone();
        spawn_local(async move {
            if let Err(error) = queries.cancel_dictionary_query(identity).await {
                log::warn!("Could not cancel native dictionary request: {error}");
            }
        });
    }
}

#[hook]
pub fn use_dictionary_search_scope() -> Rc<DictionarySearchScope> {
    use_memo((), |_| DictionarySearchScope {
        id: Uuid::now_v7().to_string(),
        generation: Cell::new(0),
    })
}
