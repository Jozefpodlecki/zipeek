use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use yew::prelude::*;
use zipeek_plugin_web::contexts::word_sets::{
    WordSetsContext, WordSetsState, use_word_set_repository,
};

use super::controller::{WordSetsBindings, use_word_sets_controller};

#[derive(Properties, PartialEq)]
pub struct WordSetsProviderProps {
    pub children: Children,
}

#[function_component(WordSetsProvider)]
pub fn word_sets_provider(props: &WordSetsProviderProps) -> Html {
    let cap_notifications = use_notification_bus();
    let cap_word_sets = use_word_set_repository();
    let initial_storage = cap_word_sets.clone();
    let state =
        use_reducer_eq(move || WordSetsState::loading(initial_storage.active_dictionary_set()));
    let WordSetsBindings {
        execute,
        select,
        reload,
        lifecycle,
    } = use_word_sets_controller(state.clone(), cap_word_sets);
    {
        let reload = reload.clone();
        let notifications = cap_notifications.word_sets.clone();
        let lifecycle = lifecycle.clone();
        use_effect_with((), move |_| {
            lifecycle.emit(true);
            reload.emit(());
            let subscription = notifications.subscribe(move || reload.emit(()));
            move || {
                lifecycle.emit(false);
                drop(subscription);
            }
        });
    }

    let context = WordSetsContext::new(state, execute, select, reload);
    html! {
        <ContextProvider<WordSetsContext> context={context}>
            {props.children.clone()}
        </ContextProvider<WordSetsContext>>
    }
}
