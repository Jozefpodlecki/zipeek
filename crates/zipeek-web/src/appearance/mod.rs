mod fonts;
mod manager;
mod motion;
mod page;
mod palette_preview;
mod provider;
mod state;
mod theme;

pub use fonts::{
    CHARACTER_SIZES, CharacterSize, HANZI_FONTS, HanziFont, character_size, font_name,
};
pub use manager::{AppearanceManager, AppearanceSettings};
pub use palette_preview::PalettePreview;
pub use provider::ThemeProvider;
pub use theme::ThemeManager;
pub use zipeek_plugin_web::contexts::appearance::{Density, Preset, use_appearance, use_theme, use_theme_commands};
