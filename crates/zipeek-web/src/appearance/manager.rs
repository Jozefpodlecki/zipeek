use wasm_bindgen_futures::spawn_local;
use web_sys::Document;
use yew::prelude::*;
use zipeek_browser::document::*;

use crate::appearance::fonts::CharacterSize;
use crate::appearance::fonts::HanziFont;
use zipeek_plugin_web::contexts::appearance::*;

use crate::appearance::motion::ThemeTransitionTimer;
use crate::settings::PreferencesService;

pub fn background_source(preset: Preset, current: &str) -> Option<String> {
    if preset == Preset::Lavender && current.starts_with("data:image/webp;base64,") {
        return None;
    }

    let source = format!("backgrounds/{}", preset.background());
    (source != current).then_some(source)
}

pub fn update_background(document: &Document, preset: Preset) {
    let Some(image) = document.get_element_by_id("app-background") else {
        return;
    };
    let current = image.get_attribute("src").unwrap_or_default();
    if let Some(source) = background_source(preset, &current) {
        if let Err(error) = image.set_attribute("src", &source) {
            log::warn!("Could not update the background image: {error:?}");
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppearanceSettings {
    pub preset: Preset,
    pub density: Density,
    pub font: HanziFont,
    pub character_size: CharacterSize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppearanceManager(BrowserDocument);

impl AppearanceManager {
    pub fn new(document: BrowserDocument) -> Self {
        Self(document)
    }

    pub fn browser_document(&self) -> &BrowserDocument {
        &self.0
    }

    pub fn apply(&self, settings: &AppearanceSettings) -> Result<(), BrowserDocumentError> {
        self.0
            .set_root_attribute("data-hanzi-font", settings.font.key)?;
        self.0
            .set_root_attribute("data-character-size", settings.character_size.key())?;
        self.apply_palette(settings.preset, settings.density)?;
        update_background(self.0.document(), settings.preset);
        self.0.set_root_attribute("data-appearance-ready", "true")
    }

    pub fn apply_palette(
        &self,
        preset: Preset,
        density: Density,
    ) -> Result<(), BrowserDocumentError> {
        self.0
            .set_root_attribute("data-theme-preset", preset.key())?;
        self.0
            .set_root_attribute("data-layout-density", density.key())?;
        Ok(())
    }
}

#[derive(Properties, PartialEq)]
pub struct AppearanceProviderProps {
    pub preferences: PreferencesService,
    pub manager: AppearanceManager,
    pub children: Children,
}

#[function_component(AppearanceProvider)]
pub fn appearance_provider(props: &AppearanceProviderProps) -> Html {
    let preferences = props.preferences.clone();
    let preset =
        use_state(move || Preset::parse(&preferences.read().preset).unwrap_or(Preset::Lavender));
    let preferences = props.preferences.clone();
    let density =
        use_state(move || Density::parse(&preferences.read().density).unwrap_or(Density::Grid));
    {
        let preferences = props.preferences.clone();
        let manager = props.manager.clone();
        let preset = preset.clone();
        let density = density.clone();
        use_effect_with(preferences.clone(), move |_| {
            let store = preferences.store().clone();
            let subscription = store.subscribe(move || {
                if let Err(error) = preferences.ensure_current() {
                    log::error!("Cannot refresh appearance preferences: {error}");
                    return;
                }
                let appearance = preferences.appearance();
                preset.set(appearance.preset);
                density.set(appearance.density);
                if let Err(error) = manager.apply(&appearance) {
                    log::error!("Cannot apply appearance preferences: {error}");
                }
            });
            move || drop(subscription)
        });
    }
    {
        let manager = props.manager.clone();
        use_effect_with((*preset, *density), move |(selected, layout)| {
            if let Err(error) = manager.apply_palette(*selected, *layout) {
                log::warn!("Could not apply appearance palette: {error:?}");
            }
            update_background(manager.browser_document().document(), *selected);
        });
    }
    let theme_root = props.manager.browser_document().root().clone();
    let theme_transition = use_mut_ref(move || ThemeTransitionTimer::new(theme_root));
    let select_preset = {
        let preset = preset.clone();
        let preferences = props.preferences.clone();
        let transition = theme_transition.clone();
        Callback::from(move |new_preset: Preset| {
            let preferences = preferences.clone();
            let preset = preset.clone();
            let transition = transition.clone();
            spawn_local(async move {
                if *preset != new_preset {
                    transition.borrow_mut().begin();
                }
                if let Err(error) = preferences
                    .update(|settings| {
                        settings.preset = new_preset.key().to_owned();
                    })
                    .await
                {
                    log::warn!("Could not save background preset: {error}");
                    return;
                }
                preset.set(preferences.appearance().preset);
            });
        })
    };
    let preview_preset = {
        let preset = preset.clone();
        let transition = theme_transition.clone();
        Callback::from(move |new_preset: Preset| {
            if *preset != new_preset {
                transition.borrow_mut().begin();
            }
            preset.set(new_preset);
        })
    };
    let select_density = {
        let density = density.clone();
        let preferences = props.preferences.clone();
        Callback::from(move |new_density: Density| {
            let density = density.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                if let Err(error) = preferences
                    .update(|settings| {
                        settings.density = new_density.key().to_owned();
                    })
                    .await
                {
                    log::warn!("Could not save layout density: {error}");
                    return;
                }
                density.set(preferences.appearance().density);
            });
        })
    };
    html! {
        <ContextProvider<Appearance> context={Appearance { preset: *preset, density: *density, select_preset, preview_preset, select_density }}>
            {props.children.clone()}
        </ContextProvider<Appearance>>
    }
}
