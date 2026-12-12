use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::{WordSpotlightSelection, use_word_query_service};
use crate::shared::request_lifecycle::use_request_scope;

use super::state::{SpotlightAction, SpotlightState};

#[hook]
pub(super) fn use_spotlight_state(
    selection: &WordSpotlightSelection,
) -> UseReducerHandle<SpotlightState> {
    let queries = use_word_query_service();
    let scope = use_request_scope();
    let state = {
        let selection = selection.clone();
        use_reducer(move || SpotlightState::new(selection))
    };
    {
        let dispatch = state.dispatcher();
        use_effect_with(selection.clone(), move |selection| {
            dispatch.dispatch(SpotlightAction::Configure(selection.clone()));
        });
    }
    {
        let dispatch = state.dispatcher();
        let previous = state.previous_id();
        let loading = state.is_loading();
        use_effect_with(
            (queries, state.selection.clone(), state.revision),
            move |(service, selection, revision)| {
                if loading {
                    let ticket = scope.begin();
                    let selection = selection.clone();
                    let service = service.clone();
                    let revision = *revision;
                    spawn_local(async move {
                        let result = service.spotlight(selection, previous).await;
                        if ticket.complete() {
                            dispatch.dispatch(SpotlightAction::Loaded(revision, result));
                        }
                    });
                }
                move || scope.invalidate()
            },
        );
    }
    state
}
