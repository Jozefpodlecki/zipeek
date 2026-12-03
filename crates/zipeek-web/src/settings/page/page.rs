use crate::platform::desktop::maintenance::AppUpdateSettings;
use crate::platform::desktop::maintenance::ModelDownloads;
use crate::app::routing::Route;
use crate::app::stage_transition::StageEntrance;
use zipeek_services::maintenance::ModelSlot;

use super::{
    ai, appearance, characters, exercises, image_server, learning, navigation,
    navigation::SettingsNavigation, practice, reset, services, speech,
};
use crate::app::hooks::use_app_environment;
use crate::app::query_params::use_query_params;
use crate::app::hooks::use_required_navigator;
use std::collections::HashMap;
use yew::prelude::*;

#[function_component(SettingsPage)]
pub fn settings_page() -> Html {
    let environment = use_app_environment();
    let is_desktop = environment.is_desktop;
    let params = use_query_params();
    let navigator = use_required_navigator();
    let section = params
        .get("section")
        .cloned()
        .filter(|section| navigation::is_valid_section(section, is_desktop))
        .unwrap_or_else(|| "appearance".to_owned());
    let active_tab = use_state(|| section.clone());
    {
        let active_tab = active_tab.clone();
        use_effect_with(section, move |section| {
            if *active_tab != *section {
                active_tab.set(section.clone());
            }
            || ()
        });
    }
    let select_tab = {
        let active_tab = active_tab.clone();
        let navigator = navigator.clone();
        Callback::from(move |name: String| {
            if !navigation::is_valid_section(&name, is_desktop) {
                return;
            }
            let params = HashMap::from([("section", name.clone())]);
            if let Err(error) = navigator.push_with_query(&Route::Settings, &params) {
                log::warn!("Could not navigate to settings section: {error}");
            }
            active_tab.set(name);
        })
    };
    let active_settings_panel = match active_tab.as_str() {
        "appearance" => html! { <appearance::AppearanceSettings /> },
        "characters" => html! { <characters::CharacterSettings /> },
        "exercises" => html! { <exercises::ExerciseSettings /> },
        "practice" => html! { <practice::PracticeSettings /> },
        "ai" => {
            html! { <ai::AiTranslationSettings /> }
        }
        "images" => {
            html! { <div class="space-y-4"><image_server::ImageServerSettings /><ModelDownloads slots={vec![ModelSlot::Image]} /></div> }
        }
        "learning" => html! { <learning::LearningSettings /> },
        "speech" => {
            html! { <speech::SpeechSettings /> }
        }
        "updates" if is_desktop => html! { <AppUpdateSettings /> },
        "services" if is_desktop => html! { <services::DesktopServicesSettings /> },
        "reset" => html! { <reset::ResetSettings /> },
        _ => Html::default(),
    };
    html! {
        <section
            data-component="settings-page"
            class="mx-auto flex w-full max-w-7xl flex-col justify-start gap-4 py-4 md:min-h-[calc(100dvh-var(--topbar-height)-3rem)]"
            data-settings-tab={(*active_tab).clone()}
        >
            <div
                class="grid min-h-0 gap-4 md:min-h-[44rem] lg:grid-cols-[12rem_minmax(0,1fr)] lg:items-start"
            >
                <SettingsNavigation
                    active_tab={(*active_tab).clone()}
                    on_select={select_tab}
                    is_desktop={is_desktop}
                />
                <div
                    id="settings-active-panel"
                    class="min-w-0 min-h-[24rem] lg:min-h-[38rem] lg:[&>div>section]:min-h-[38rem]"
                    data-settings-active-panel=""
                    role="region"
                    aria-label="Selected settings section"
                >
                    <StageEntrance key={(*active_tab).clone()}>{active_settings_panel}</StageEntrance>
                </div>
            </div>
        </section>
    }
}
