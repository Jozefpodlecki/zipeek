use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::browse_controller::BrowseController;
use crate::app::query_params::use_query_params;
use crate::platform::database::hooks::use_word_query_service;
use crate::dictionary::state::BrowseAction;
use crate::dictionary::state::BrowseState;

#[derive(Properties, PartialEq)]
pub(crate) struct BrowseProviderProps {
    pub children: Children,
}

#[function_component(BrowseProvider)]
pub(crate) fn browse_provider(props: &BrowseProviderProps) -> Html {
    let params = use_query_params();
    let initial_query = params.get("query").cloned().unwrap_or_default();
    let state = use_reducer_eq(move || BrowseState::from_search_query(&initial_query));
    let words = use_word_query_service();

    {
        let dispatch = state.dispatcher();
        let request = state.request.clone();
        let generation = state.generation;
        let blocked = state.blocked.clone();
        use_effect_with(
            (request, generation, words, blocked),
            move |(request, generation, words, blocked)| {
                let (abort, registration) = AbortHandle::new_pair();
                if blocked.is_none() {
                    let request = request.clone();
                    let words = words.clone();
                    let dispatch = dispatch.clone();
                    let generation = *generation;
                    spawn_local(async move {
                        let future = async {
                            let result = words
                                .browse_search(&request)
                                .await
                                .map_err(|error| error.to_string());
                            dispatch.dispatch(BrowseAction::Completed(generation, result));
                        };
                        let _ = Abortable::new(future, registration).await;
                    });
                }
                move || abort.abort()
            },
        );
    }

    html! {
        <ContextProvider<BrowseController> context={BrowseController(state)}>
            {props.children.clone()}
        </ContextProvider<BrowseController>>
    }
}
