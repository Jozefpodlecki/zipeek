use zipeek_application::dictionary::{LexicalEntryDescriptor, ProficiencyDescriptor, WrittenFormDescriptor};
use zipeek_application::preferences::{LexicalFieldSetting, LexicalPresentationField, PresentationLayout};
use zipeek_plugin_web::{ProductComposition, WebPlugin};

const PLUGINS: &[WebPlugin] = &[
    #[cfg(feature = "hanzi-studio")]
    zipeek_plugin_hanzi::HANZI_PLUGIN,
];

const BROWSE_PRESENTATION_DEFAULTS: &[LexicalFieldSetting] = &[
    LexicalFieldSetting::new(LexicalPresentationField::PrimaryForm, true),
    LexicalFieldSetting::new(LexicalPresentationField::AlternativeForm, true),
    LexicalFieldSetting::new(LexicalPresentationField::Pronunciation, true),
    LexicalFieldSetting::new(LexicalPresentationField::Meaning, true),
    LexicalFieldSetting::new(LexicalPresentationField::EntryType, true),
    LexicalFieldSetting::new(LexicalPresentationField::PartOfSpeech, true),
    LexicalFieldSetting::new(LexicalPresentationField::Proficiency, false),
];

fn browse_presentation_example() -> LexicalEntryDescriptor {
    LexicalEntryDescriptor {
        primary_form: WrittenFormDescriptor::new("学习", "zh-Hans"),
        alternative_form: Some(WrittenFormDescriptor::new("學習", "zh-Hant")),
        pronunciation: Some("xuéxí".to_owned()),
        meaning: Some("to study; to learn".to_owned()),
        entry_type: Some("word".to_owned()),
        expression_subtype: None,
        parts_of_speech: vec!["verb".to_owned()],
        proficiency: vec![ProficiencyDescriptor {
            framework: "HSK 3.0".to_owned(),
            level: "1".to_owned(),
        }],
    }
}

const DEFAULT_DRAWER_ORDER: &[&str] = &[
    "core.home", "core.profile", "core.stats", "core.practice", "core.courses", "core.browse",
    #[cfg(feature = "hanzi-studio")]
    "hanzi.studio",
    "core.sentences", "core.games", "core.record", "core.discover",
    "core.settings", "core.docs",
];

pub const MANDARIN: ProductComposition = ProductComposition {
    plugins: PLUGINS,
    drawer_order: DEFAULT_DRAWER_ORDER,
    browse_defaults: BROWSE_PRESENTATION_DEFAULTS,
    browse_layout: PresentationLayout::Vertical,
    browse_example: browse_presentation_example,
};
