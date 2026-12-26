use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::preferences::DiscoveryPreferences;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use crate::settings::use_preferences_service;

#[derive(Clone, Copy)]
enum Setting {
    Images,
    Audio,
    Text,
    Reveal,
    Autoplay,
}

impl Setting {
    fn set(self, preferences: &mut DiscoveryPreferences, checked: bool) {
        match self {
            Self::Images => preferences.images = checked,
            Self::Audio => preferences.audio = checked,
            Self::Text => preferences.text = checked,
            Self::Reveal => {
                preferences.reveal_meaning = checked;
                preferences.reveal_pinyin = checked;
            }
            Self::Autoplay => preferences.autoplay = checked,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DiscoverySettingsProps {
    pub preferences: DiscoveryPreferences,
    pub on_change: Callback<DiscoveryPreferences>,
}

#[function_component(DiscoverySettings)]
pub fn discovery_settings(props: &DiscoverySettingsProps) -> Html {
    let service = use_preferences_service();
    let error = use_state_eq(|| None::<String>);
    let settings = props.preferences;
    let field = |setting: Setting, label: &'static str, marker: &'static str, checked: bool| {
        let service = service.clone();
        let on_change = props.on_change.clone();
        let error = error.clone();
        let change = Callback::from(move |checked_now: bool| {
            let service = service.clone();
            let error = error.clone();
            let on_change = on_change.clone();
            spawn_local(async move {
                match service
                    .update(|preferences| setting.set(&mut preferences.discovery, checked_now))
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                        on_change.emit(service.read().discovery);
                    }
                    Err(message) => {
                        error.set(Some(message));
                    }
                }
            });
        });
        html! {
            <label class="flex items-center justify-between gap-3 py-1.5 text-sm">
                <span>{label}</span>
                <Checkbox
                    state={CheckState::from(checked)}
                    on_change={change}
                    data={DataAttributes::default().with("data-discover-preference", marker)}
                />
            </label>
        }
    };
    html! {
        <div
            class="mt-3 space-y-3 border-t border-line pt-3"
            data-component="discover-settings"
        >
            <fieldset>
                <legend class={Typography::BodyMuted.class()}>{"Presentation"}</legend>
                {field(Setting::Images, "Images", "images", settings.images)}
                {field(Setting::Audio, "Audio", "audio", settings.audio)}
                {field(Setting::Text, "Mix in text-only items", "text", settings.text)}
                <p class={Typography::Caption.class()}>{"Text is always a fallback. Enable text-only items to mix them into media discovery."}</p>
            </fieldset>
            <fieldset class="border-t border-line pt-2">
                <legend class={Typography::BodyMuted.class()}>{"Reveal and playback"}</legend>
                {field(Setting::Reveal, "Reveal Pinyin and meaning automatically", "reveal", settings.reveal_meaning || settings.reveal_pinyin)}
                {field(Setting::Autoplay, "Autoplay audio discoveries", "autoplay", settings.autoplay)}
            </fieldset>
            if let Some(message) = error.as_ref() {
                <p
                    role="alert"
                    class="text-sm text-danger"
                >{message}</p>
            }
        </div>
    }
}
