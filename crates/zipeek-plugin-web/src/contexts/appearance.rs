use yew::prelude::*;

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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn is_dark(self) -> bool {
        self == Self::Dark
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

#[derive(Clone, PartialEq)]
pub struct ThemeCommands(Callback<()>);

impl ThemeCommands {
    pub fn new(toggle: Callback<()>) -> Self {
        Self(toggle)
    }

    pub fn toggle(&self) {
        self.0.emit(());
    }
}

#[hook]
pub fn use_appearance() -> Appearance {
    use_context::<Appearance>().expect("AppearanceProvider must wrap appearance consumers")
}

#[hook]
pub fn use_theme() -> Theme {
    use_context::<Theme>().expect("Theme provider is missing; mount ThemeProvider")
}

#[hook]
pub fn use_theme_commands() -> ThemeCommands {
    use_context::<ThemeCommands>().expect("ThemeCommands provider is missing; mount ThemeProvider")
}
