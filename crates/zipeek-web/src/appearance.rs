use web_sys::Document;
use yew::prelude::*;
use zipeek_browser::document::{BrowserDocument, BrowserDocumentError};

use crate::font_preference::{CharacterSize, HanziFont};

use crate::{preferences::PreferencesService, theme_motion::ThemeTransitionTimer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Lavender,
    Jade,
    Sunset,
    Midnight,
    Ink,
    Maple,
}

impl Preset {
    pub const ALL: [Self; 6] = [
        Self::Lavender,
        Self::Jade,
        Self::Sunset,
        Self::Midnight,
        Self::Ink,
        Self::Maple,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Lavender => "lavender",
            Self::Jade => "jade",
            Self::Sunset => "sunset",
            Self::Midnight => "midnight",
            Self::Ink => "ink",
            Self::Maple => "maple",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Lavender => "Lavender Classic",
            Self::Jade => "Jade Light",
            Self::Sunset => "Sunset Warm",
            Self::Midnight => "Midnight Blue",
            Self::Ink => "Ink Minimal",
            Self::Maple => "Autumn Maple",
        }
    }

    pub const fn background(self) -> &'static str {
        match self {
            Self::Lavender => "lavender.webp",
            Self::Jade => "jade.webp",
            Self::Sunset => "sunset.webp",
            Self::Midnight => "midnight.webp",
            Self::Ink => "ink.webp",
            Self::Maple => "maple.webp",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Lavender => "Wisteria, lavender mist, spring mountain lake",
            Self::Jade => "Bamboo forest, green mountain valley, morning light",
            Self::Sunset => "Peach sunset, mountain lake, waterside pavilion",
            Self::Midnight => "Moonlit lake, indigo mountains, night sky",
            Self::Ink => "Monochrome brush painting, mist, negative space",
            Self::Maple => "Golden maples, mountain stream, stone bridge",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.key() == value)
    }
}

pub(crate) fn background_source(preset: Preset, current: &str) -> Option<String> {
    if preset == Preset::Lavender && current.starts_with("data:image/webp;base64,") {
        return None;
    }

    let source = format!("public/backgrounds/{}", preset.background());
    (source != current).then_some(source)
}

pub(crate) fn update_background(document: &Document, preset: Preset) {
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
pub enum Density {
    Grid,
    Comfortable,
    Compact,
}

impl Density {
    pub const ALL: [Self; 3] = [Self::Grid, Self::Comfortable, Self::Compact];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|density| density.key() == value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AppearanceSettings {
    pub(crate) preset: Preset,
    pub(crate) density: Density,
    pub(crate) font: HanziFont,
    pub(crate) character_size: CharacterSize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AppearanceManager(BrowserDocument);

impl AppearanceManager {
    pub(crate) fn new(document: BrowserDocument) -> Self {
        Self(document)
    }

    pub(crate) fn browser_document(&self) -> &BrowserDocument {
        &self.0
    }

    pub(crate) fn apply(&self, settings: &AppearanceSettings) -> Result<(), BrowserDocumentError> {
        self.0.set_root_attribute("data-hanzi-font", settings.font.key)?;
        self.0.set_root_attribute("data-character-size", settings.character_size.key())?;
        self.apply_palette(settings.preset, settings.density)?;
        update_background(self.0.document(), settings.preset);
        self.0.set_root_attribute("data-appearance-ready", "true")
    }

    pub(crate) fn apply_palette(
        &self,
        preset: Preset,
        density: Density,
    ) -> Result<(), BrowserDocumentError> {
        self.0.set_root_attribute("data-theme-preset", preset.key())?;
        self.0.set_root_attribute("data-layout-density", density.key())?;
        Ok(())
    }
}

#[derive(Clone, PartialEq)]
pub struct Appearance {
    pub preset: Preset,
    pub density: Density,
    pub select_preset: Callback<Preset>,
    pub preview_preset: Callback<Preset>,
    pub select_density: Callback<Density>,
}

#[derive(Properties, PartialEq)]
pub(crate) struct AppearanceProviderProps {
    pub preferences: PreferencesService,
    pub manager: AppearanceManager,
    pub children: Children,
}

#[function_component(AppearanceProvider)]
pub(crate) fn appearance_provider(props: &AppearanceProviderProps) -> Html {
    let preferences = props.preferences.clone();
    let preset = use_state(move || {
        Preset::parse(&preferences.read().preset)
            .unwrap_or(Preset::Lavender)
    });
    let preferences = props.preferences.clone();
    let density = use_state(move || {
        Density::parse(&preferences.read().density)
            .unwrap_or(Density::Grid)
    });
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
            if *preset != new_preset {
                transition.borrow_mut().begin();
            }
            if let Err(error) = preferences.update(|settings| {
                settings.preset = new_preset.key().to_owned();
            }) {
                log::warn!("Could not save background preset: {error}");
            }
            preset.set(new_preset);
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
            if let Err(error) = preferences.update(|settings| {
                settings.density = new_density.key().to_owned();
            }) {
                log::warn!("Could not save layout density: {error}");
            }
            density.set(new_density);
        })
    };
    html! {
        <ContextProvider<Appearance> context={Appearance { preset: *preset, density: *density, select_preset, preview_preset, select_density }}>
            {props.children.clone()}
        </ContextProvider<Appearance>>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_have_stable_distinct_keys() {
        let keys: Vec<_> = Preset::ALL.iter().map(|preset| preset.key()).collect();
        assert_eq!(keys.len(), 6);
        for key in keys {
            assert_eq!(Preset::parse(key).unwrap().key(), key);
        }
    }
    #[test]
    fn each_preset_has_a_distinct_background() {
        let names: std::collections::HashSet<_> = Preset::ALL
            .iter()
            .map(|preset| preset.background())
            .collect();
        assert_eq!(names.len(), Preset::ALL.len());
    }

    #[test]
    fn embedded_lavender_remains_the_first_paint_background() {
        assert_eq!(
            background_source(Preset::Lavender, "data:image/webp;base64,abc"),
            None
        );
    }

    #[test]
    fn saved_presets_replace_the_first_paint_background() {
        assert_eq!(
            background_source(Preset::Jade, "data:image/webp;base64,abc").as_deref(),
            Some("public/backgrounds/jade.webp")
        );
        assert_eq!(
            background_source(Preset::Jade, "public/backgrounds/jade.webp"),
            None
        );
    }

    #[test]
    fn density_rejects_invalid_values() {
        assert_eq!(Density::parse("unknown"), None);
        assert_eq!(Density::parse("compact"), Some(Density::Compact));
    }
}
