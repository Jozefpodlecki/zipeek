use crate::settings::preferences::PreferencesService;
use yew::prelude::*;
use zipeek_application::preferences::Preferences;

#[hook]
pub fn use_preferences_service() -> PreferencesService {
    let preferences =
        use_context::<PreferencesService>().expect("Application preferences provider is required");
    let update = use_force_update();
    {
        let store = preferences.store().clone();
        use_effect_with(store.clone(), move |_| {
            let subscription = store.subscribe(move || update.force_update());
            move || drop(subscription)
        });
    }
    preferences
}

#[hook]
pub fn use_preference_value<T>(select: fn(&Preferences) -> T) -> UseStateHandle<T>
where
    T: Clone + PartialEq + 'static,
{
    let preferences = use_preferences_service();
    let initial = select(&preferences.read());
    let state = use_state_eq(move || initial);
    {
        let state = state.clone();
        let store = preferences.store().clone();
        use_effect_with(store.clone(), move |_| {
            let current = store.clone();
            let subscription = store.subscribe(move || state.set(select(&current.read())));
            move || drop(subscription)
        });
    }
    state
}
