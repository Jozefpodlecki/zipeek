use crate::app::*;
use crate::platform::desktop::maintenance::*;
use crate::platform::service_hooks::use_runtime_kind;
use crate::shared::ui::use_scroller;
use std::collections::HashMap;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::ModelSlot;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

use super::{
    ai::AiTranslationSettings, appearance::AppearanceSettings, characters::CharacterSettings,
    database::DatabaseSettings, exercises::ExerciseSettings, image_server::ImageServerSettings,
    learning::LearningSettings, navigation::*, presentation::PresentationSettings,
    reset::ResetSettings, services::ServicesSettings, speech::SpeechSettings,
};

#[function_component(SettingsPage)]
pub fn settings_page() -> Html {
    let runtime = use_runtime_kind();
    let params = use_query_params();
    let navigator = use_required_navigator();
    let scroller = use_scroller();
    let section = params
        .get("section")
        .and_then(|key| SettingsSection::from_key(key, runtime));
    let active = section.unwrap_or(SettingsSection::Appearance);
    let overview_heading = use_node_ref();
    let back_button = use_node_ref();
    let previous_section = use_mut_ref(|| section);
    {
        let overview_heading = overview_heading.clone();
        let back_button = back_button.clone();
        use_effect_with(section, move |section| {
            if previous_section.replace(*section) != *section {
                scroller.to_top();
                let destination = if section.is_some() {
                    &back_button
                } else {
                    &overview_heading
                };
                if let Some(element) = destination.cast::<HtmlElement>() {
                    if element.get_bounding_client_rect().width() > 0.0 {
                        let _ = element.focus();
                    }
                }
            }
        });
    }
    let select_tab = {
        let navigator = navigator.clone();
        Callback::from(move |selected: SettingsSection| {
            if section == Some(selected) {
                return;
            }
            let params = HashMap::from([("section", selected.key())]);
            if let Err(error) = navigator.push_with_query(&Route::Settings, &params) {
                log::warn!("Could not navigate to settings section: {error}");
            }
        })
    };
    let back = Callback::from(move |_: MouseEvent| navigator.replace(&Route::Settings));
    let active_settings_panel = match active {
        SettingsSection::Appearance => html! { <AppearanceSettings /> },
        SettingsSection::Presentation => html! { <PresentationSettings /> },
        SettingsSection::Characters => html! { <CharacterSettings /> },
        SettingsSection::Exercises => html! { <ExerciseSettings /> },
        SettingsSection::Ai => html! { <AiTranslationSettings /> },
        SettingsSection::Images => html! {
            <div class="min-w-0 space-y-4">
                <ImageServerSettings />
                if runtime.supports_managed_services() {
                    <ModelDownloads slots={vec![ModelSlot::Image]} />
                }
            </div>
        },
        SettingsSection::Learning => html! { <LearningSettings /> },
        SettingsSection::Database => html! { <DatabaseSettings /> },
        SettingsSection::Speech => html! { <SpeechSettings /> },
        SettingsSection::Updates => html! { <AppUpdateSettings /> },
        SettingsSection::Services => html! { <ServicesSettings runtime={runtime} /> },
        SettingsSection::Reset => html! { <ResetSettings /> },
    };
    html! {
        <section
            data-component="settings-page"
            class="mx-auto w-full min-w-0 max-w-7xl py-2 sm:py-4"
            data-settings-tab={active.key()}
            data-settings-view={if section.is_some() { "section" } else { "overview" }}
        >
            <div
                data-settings-layout=""
                class="grid min-h-0 min-w-0 gap-4"
            >
                <SettingsNavigation
                    active_tab={active}
                    on_select={select_tab}
                    {runtime}
                    heading_ref={overview_heading}
                />
                <div
                    id="settings-active-panel"
                    class="min-w-0 space-y-3"
                    data-settings-active-panel=""
                    role="region"
                    aria-label="Selected settings section"
                >
                    <Button
                        variant={ButtonVariant::Secondary}
                        class="inline-flex min-h-11 items-center gap-2 px-3 text-sm"
                        node_ref={back_button}
                        on_click={back}
                        data={DataAttributes::default().with("data-settings-back", "")}
                    >
                        <Icon
                            data={IconData::LUCIDE_ARROW_LEFT}
                            width="18px"
                            height="18px"
                        />
                        {"All settings"}
                    </Button>
                    if section.is_some() {
                        <StageEntrance key={active.key()}>{active_settings_panel}</StageEntrance>
                    } else {
                        {active_settings_panel}
                    }
                </div>
            </div>
        </section>
    }
}
