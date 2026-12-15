use std::cell::Cell;
use wasm_bindgen_futures::spawn_local;
use zipeek_db::contracts::DictionaryRequestIdentity;

use super::WordQueryService;

pub struct DictionarySearchScope {
    id: String,
    generation: Cell<u64>,
}

impl DictionarySearchScope {
    pub fn new(id: String) -> Self {
        Self {
            id,
            generation: Cell::new(0),
        }
    }

    pub fn begin(&self, service: &WordQueryService) -> DictionarySearchRequest {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let identity = DictionaryRequestIdentity {
            scope: self.id.clone(),
            generation,
        };
        DictionarySearchRequest {
            queries: service.with_search_scope(identity.clone()),
            identity,
        }
    }
}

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
