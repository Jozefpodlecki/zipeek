use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LexicalPresentationField {
    PrimaryForm,
    AlternativeForm,
    Pronunciation,
    Meaning,
    EntryType,
    PartOfSpeech,
    Proficiency,
}

impl LexicalPresentationField {
    pub const fn key(self) -> &'static str {
        match self {
            Self::PrimaryForm => "primary_form",
            Self::AlternativeForm => "alternative_form",
            Self::Pronunciation => "pronunciation",
            Self::Meaning => "meaning",
            Self::EntryType => "entry_type",
            Self::PartOfSpeech => "part_of_speech",
            Self::Proficiency => "proficiency",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::PrimaryForm => "Primary written form",
            Self::AlternativeForm => "Alternative written form",
            Self::Pronunciation => "Pronunciation",
            Self::Meaning => "Meaning summary",
            Self::EntryType => "Entry type",
            Self::PartOfSpeech => "Part of speech",
            Self::Proficiency => "Proficiency level",
        }
    }

    pub const fn required(self) -> bool {
        matches!(self, Self::PrimaryForm)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexicalFieldSetting {
    field: LexicalPresentationField,
    visible: bool,
}

impl LexicalFieldSetting {
    pub const fn new(field: LexicalPresentationField, visible: bool) -> Self {
        Self { field, visible }
    }

    pub const fn field(self) -> LexicalPresentationField {
        self.field
    }

    pub const fn visible(self) -> bool {
        self.visible
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentationDirection {
    Earlier,
    Later,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexicalPresentationChange {
    Visibility(LexicalPresentationField, bool),
    Move(LexicalPresentationField, PresentationDirection),
    Reset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LexicalPresentationProfile(Vec<LexicalFieldSetting>);

impl LexicalPresentationProfile {
    pub fn resolve(defaults: &[LexicalFieldSetting], preference: Option<&Self>) -> Self {
        let mut fields = vec![LexicalFieldSetting::new(
            LexicalPresentationField::PrimaryForm,
            true,
        )];
        let requested = preference.map_or(&[][..], Self::fields);
        for setting in requested.iter().chain(defaults) {
            if defaults.iter().any(|default| default.field == setting.field)
                && !fields.iter().any(|existing| existing.field == setting.field)
            {
                fields.push(*setting);
            }
        }
        Self(fields)
    }

    pub fn fields(&self) -> &[LexicalFieldSetting] {
        &self.0
    }

    fn move_indices(
        &self,
        field: LexicalPresentationField,
        direction: PresentationDirection,
    ) -> Option<(usize, usize)> {
        if field.required() {
            return None;
        }
        let index = self.0.iter().position(|setting| setting.field == field)?;
        let target = match direction {
            PresentationDirection::Earlier => index.checked_sub(1)?,
            PresentationDirection::Later => index.checked_add(1)?,
        };
        let other = self.0.get(target)?;
        (!other.field.required()).then_some((index, target))
    }

    pub fn can_move(&self, field: LexicalPresentationField, direction: PresentationDirection) -> bool {
        self.move_indices(field, direction).is_some()
    }

    fn set_visible(&mut self, field: LexicalPresentationField, visible: bool) {
        if field.required() {
            return;
        }
        if let Some(setting) = self.0.iter_mut().find(|setting| setting.field == field) {
            setting.visible = visible;
        }
    }

    fn move_field(&mut self, field: LexicalPresentationField, direction: PresentationDirection) {
        if let Some((index, target)) = self.move_indices(field, direction) {
            self.0.swap(index, target);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresentationPreferences {
    lexical_browse: Option<LexicalPresentationProfile>,
}

impl PresentationPreferences {
    pub fn lexical_browse(&self, defaults: &[LexicalFieldSetting]) -> LexicalPresentationProfile {
        LexicalPresentationProfile::resolve(defaults, self.lexical_browse.as_ref())
    }

    pub fn change_lexical_browse(
        &mut self,
        defaults: &[LexicalFieldSetting],
        change: LexicalPresentationChange,
    ) -> LexicalPresentationProfile {
        let mut profile = self.lexical_browse(defaults);
        match change {
            LexicalPresentationChange::Visibility(field, visible) => {
                profile.set_visible(field, visible);
            }
            LexicalPresentationChange::Move(field, direction) => {
                profile.move_field(field, direction);
            }
            LexicalPresentationChange::Reset => {
                self.lexical_browse = None;
                return self.lexical_browse(defaults);
            }
        }
        self.lexical_browse = Some(profile.clone());
        profile
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::Preferences;
    use LexicalPresentationField::*;

    const DEFAULTS: &[LexicalFieldSetting] = &[
        LexicalFieldSetting::new(PrimaryForm, true),
        LexicalFieldSetting::new(Pronunciation, true),
        LexicalFieldSetting::new(Meaning, true),
        LexicalFieldSetting::new(Proficiency, false),
    ];

    #[test]
    fn profile_preserves_required_identity_and_applies_only_supported_fields() {
        let stored = LexicalPresentationProfile(vec![
            LexicalFieldSetting::new(PrimaryForm, false),
            LexicalFieldSetting::new(AlternativeForm, true),
            LexicalFieldSetting::new(Meaning, false),
            LexicalFieldSetting::new(Meaning, true),
        ]);
        let profile = LexicalPresentationProfile::resolve(DEFAULTS, Some(&stored));
        assert_eq!(profile.fields(), &[
            LexicalFieldSetting::new(PrimaryForm, true),
            LexicalFieldSetting::new(Meaning, false),
            LexicalFieldSetting::new(Pronunciation, true),
            LexicalFieldSetting::new(Proficiency, false),
        ]);
    }

    #[test]
    fn preferences_round_trip_order_visibility_and_restore_product_defaults() {
        let mut preferences = Preferences::default();
        preferences.font = "serif".to_owned();
        preferences.presentation.change_lexical_browse(
            DEFAULTS, LexicalPresentationChange::Visibility(Meaning, false),
        );
        preferences.presentation.change_lexical_browse(
            DEFAULTS, LexicalPresentationChange::Move(Meaning, PresentationDirection::Earlier),
        );
        preferences.presentation.change_lexical_browse(
            DEFAULTS, LexicalPresentationChange::Visibility(PrimaryForm, false),
        );
        preferences.presentation.change_lexical_browse(
            DEFAULTS, LexicalPresentationChange::Move(Meaning, PresentationDirection::Earlier),
        );
        let encoded = serde_json::to_string(&preferences).unwrap();
        let mut restored = Preferences::parse(&encoded).unwrap();
        assert_eq!(restored, preferences);
        assert_eq!(restored.presentation.lexical_browse(DEFAULTS).fields(), &[
            LexicalFieldSetting::new(PrimaryForm, true),
            LexicalFieldSetting::new(Meaning, false),
            LexicalFieldSetting::new(Pronunciation, true),
            LexicalFieldSetting::new(Proficiency, false),
        ]);
        assert!(!restored.presentation.lexical_browse(DEFAULTS).can_move(
            PrimaryForm, PresentationDirection::Later,
        ));
        let reset = restored.presentation.change_lexical_browse(DEFAULTS, LexicalPresentationChange::Reset);
        assert_eq!(reset.fields(), DEFAULTS);
        assert_eq!(restored.presentation, PresentationPreferences::default());
        assert_eq!(restored.font, "serif");
    }
}
