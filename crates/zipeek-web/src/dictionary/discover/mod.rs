mod settings;

use yew::prelude::*;
use zipeek_application::preferences::DiscoveryPreferences;
use zipeek_ui::typography::Typography;

use crate::settings::use_preferences_service;
use crate::shared::randomness::random_seed;

use super::*;
use settings::DiscoverySettings;

#[function_component(Discover)]
pub fn discover() -> Html {
    let criteria = use_state_eq(LexicalCriteria::default);
    let service = use_preferences_service();
    let preferences = use_state_eq(|| service.read().discovery);
    let seed = use_state(|| {
        random_seed().unwrap_or_else(|error| {
            log::warn!("Discover presentation randomness unavailable: {error}");
            0
        })
    });
    let on_change = {
        let criteria = criteria.clone();
        Callback::from(move |value: LexicalCriteria| criteria.set(value))
    };
    let on_preferences = {
        let preferences = preferences.clone();
        Callback::from(move |value: DiscoveryPreferences| preferences.set(value))
    };
    html! {
        <main
            data-component="discover-page"
            class="mx-auto flex w-full max-w-2xl flex-col gap-3 py-3"
        >
            <header class="flex items-center justify-between gap-3">
                <h1 class={Typography::Subheading.class()}>{"Discover"}</h1>
                <LexicalFilterPicker
                    criteria={(*criteria).clone()}
                    {on_change}
                >
                    <DiscoverySettings
                        preferences={*preferences}
                        on_change={on_preferences}
                    />
                </LexicalFilterPicker>
            </header>
            <WordSpotlight compact=true criteria={(*criteria).clone()} discovery_preferences={*preferences} discovery_seed={*seed} />
        </main>
    }
}
