use yew::prelude::*;
use zipeek_services::preferences::PreferencesStore;

#[hook]
pub fn use_preferences_store() -> PreferencesStore {
    let store = use_context::<PreferencesStore>()
        .expect("Application preferences store provider is required");
    let update = use_force_update();
    {
        let store = store.clone();
        use_effect_with(store.clone(), move |_| {
            let subscription = store.subscribe(move || update.force_update());
            move || drop(subscription)
        });
    }
    store
}
