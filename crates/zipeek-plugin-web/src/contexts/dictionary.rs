use std::rc::Rc;
use uuid::Uuid;
use yew::prelude::*;
use zipeek_services::dictionary::{Dictionary, DictionarySearchScope, WordQueryService};

#[hook]
pub fn use_dictionary() -> Dictionary {
    use_context::<Dictionary>().expect("Dictionary provider is missing; mount DatabaseProvider")
}

#[hook]
pub fn use_word_query_service() -> WordQueryService {
    use_context::<WordQueryService>().expect("WordQueryService requires a ready DatabaseBoundary")
}

#[hook]
pub fn use_dictionary_search_scope() -> Rc<DictionarySearchScope> {
    use_memo((), |_| DictionarySearchScope::new(Uuid::now_v7().to_string()))
}
