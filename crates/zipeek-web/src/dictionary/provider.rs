use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::app::use_query_params;
use crate::dictionary::browse_controller::BrowseController;
use crate::dictionary::state::BrowseAction;
use crate::dictionary::state::BrowseState;
use crate::dictionary::*;

#[derive(Properties, PartialEq)]
pub struct BrowseProviderProps {
    pub children: Children,
}

#[function_component(BrowseProvider)]
pub fn browse_provider(props: &BrowseProviderProps) -> Html {
    let params = use_query_params();
    let initial_query = params.get("query").cloned().unwrap_or_default();
    let query = initial_query.clone();
    let state = use_reducer_eq(move || BrowseState::from_search_query(&initial_query));
    {
        let dispatch = state.dispatcher();
        use_effect_with(query, move |query| {
            dispatch.dispatch(BrowseAction::RouteSearch(query.clone()));
        });
    }
    let words = use_word_query_service();
    let scope = use_dictionary_search_scope();

    {
        let dispatch = state.dispatcher();
        let request = state.request.clone();
        let generation = state.generation;
        let blocked = state.blocked.clone();
        use_effect_with(
            (request, generation, words, blocked),
            move |(request, generation, words, blocked)| {
                let (abort, registration) = AbortHandle::new_pair();
                let operation = blocked.is_none().then(|| scope.begin(words));
                if let Some(operation) = &operation {
                    let request = request.clone();
                    let words = operation.queries();
                    let dispatch = dispatch.clone();
                    let generation = *generation;
                    spawn_local(async move {
                        let future = async {
                            let result = words.browse_search(&request).await.map_err(Into::into);
                            dispatch.dispatch(BrowseAction::Completed(generation, result));
                        };
                        let _ = Abortable::new(future, registration).await;
                    });
                }
                move || {
                    abort.abort();
                    drop(operation);
                }
            },
        );
    }

    html! {
        <ContextProvider<BrowseController> context={BrowseController::new(state)}>
            {props.children.clone()}
        </ContextProvider<BrowseController>>
    }
}
