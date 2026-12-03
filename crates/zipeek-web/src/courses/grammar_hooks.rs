use crate::platform::database::queries::GrammarPatternRow;
use crate::platform::database::hooks::use_word_query_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[hook]
pub(crate) fn use_grammar_catalogue() -> (UseStateHandle<Option<Result<Vec<GrammarPatternRow>, String>>>, UseStateHandle<u32>) {
    let service = use_word_query_service();
    let catalogue = use_state(|| None::<Result<Vec<GrammarPatternRow>, String>>);
    let retry = use_state(|| 0_u32);
    {
        let catalogue = catalogue.clone();
        use_effect_with((service, *retry), move |(service, _)| {
            let service = service.clone();
            let cancelled = std::rc::Rc::new(std::cell::Cell::new(false));
            let task_cancelled = cancelled.clone();
            catalogue.set(None);
            spawn_local(async move {
                let result = service.grammar_catalogue().await.map_err(|error| error.to_string());
                if !task_cancelled.get() { catalogue.set(Some(result)); }
            });
            move || cancelled.set(true)
        });
    }
    (catalogue, retry)
}
