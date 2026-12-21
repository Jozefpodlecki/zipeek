use super::mandarin;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWritingIdentity;

impl fmt::Display for InvalidWritingIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Invalid canonical language or orthography code")
    }
}

macro_rules! writing_identity {
    ($name:ident, $valid:expr) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl FromStr for $name {
            type Err = InvalidWritingIdentity;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                if ($valid)(value) {
                    Ok(Self(value.to_owned()))
                } else {
                    Err(InvalidWritingIdentity)
                }
            }
        }
        impl TryFrom<String> for $name {
            type Error = InvalidWritingIdentity;
            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }
        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

writing_identity!(LanguageCode, |value: &str| value.len() == 3
    && value.bytes().all(|byte| byte.is_ascii_lowercase()));
writing_identity!(OrthographyCode, |value: &str| !value.is_empty()
    && value.len() <= 96
    && value.as_bytes()[0].is_ascii_lowercase()
    && value.bytes().all(|byte| byte.is_ascii_lowercase()
        || byte.is_ascii_digit()
        || byte == b'-')
    && !value.ends_with('-')
    && !value.contains("--"));

writing_identity!(NotationCode, registry_code);
writing_identity!(LanguageVarietyCode, registry_code);
writing_identity!(ProficiencyFrameworkCode, registry_code);
writing_identity!(ProficiencyLevelCode, |value: &str| !value.is_empty() && value.len() <= 32 && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'));

fn registry_code(value: &str) -> bool {
    !value.is_empty() && value.len() <= 96 && value.as_bytes()[0].is_ascii_lowercase()
        && value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_')
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WrittenFormInput")]
pub struct WrittenForm {
    language_code: LanguageCode,
    orthography_code: OrthographyCode,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenFormInput {
    language_code: LanguageCode,
    orthography_code: OrthographyCode,
    text: String,
}

impl TryFrom<WrittenFormInput> for WrittenForm {
    type Error = &'static str;
    fn try_from(value: WrittenFormInput) -> Result<Self, Self::Error> {
        Self::new(value.language_code, value.orthography_code, value.text)
    }
}

impl WrittenForm {
    pub fn new(
        language_code: LanguageCode,
        orthography_code: OrthographyCode,
        text: String,
    ) -> Result<Self, &'static str> {
        if text.trim().is_empty() || text.chars().any(char::is_control) {
            return Err("Written text must be nonempty and contain no controls");
        }
        Ok(Self {
            language_code,
            orthography_code,
            text,
        })
    }
    pub fn language_code(&self) -> &LanguageCode {
        &self.language_code
    }
    pub fn orthography_code(&self) -> &OrthographyCode {
        &self.orthography_code
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn normalized_text(&self) -> String {
        if self.language_code.as_str() != "cmn" {
            return self.text.clone();
        }
        mandarin::normalized_sentence_key(&self.text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrthographyMetadata {
    pub code: OrthographyCode,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry<T> { pub code: T, pub label: String }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProficiencyFrameworkMetadata {
    pub code: ProficiencyFrameworkCode,
    pub label: String,
    pub levels: Vec<RegistryEntry<ProficiencyLevelCode>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DictionaryWritingProfile {
    pub language_code: LanguageCode,
    pub language_tag: String,
    pub name: String,
    pub native_name: String,
    pub orthographies: Vec<OrthographyMetadata>,
    pub notations: Vec<RegistryEntry<NotationCode>>,
    pub varieties: Vec<RegistryEntry<LanguageVarietyCode>>,
    pub proficiency_frameworks: Vec<ProficiencyFrameworkMetadata>,
}

impl DictionaryWritingProfile {
    pub fn validate(&self) -> Result<(), &'static str> {
        let mut codes = BTreeSet::new();
        if self.language_tag.trim().is_empty()
            || self.name.trim().is_empty()
            || self.native_name.trim().is_empty()
            || self.orthographies.is_empty()
            || self
                .orthographies
                .iter()
                .any(|item| item.label.trim().is_empty() || !codes.insert(&item.code))
        {
            return Err("Invalid dictionary writing registry");
        }
        if !valid_registry_entries(&self.notations) || !valid_registry_entries(&self.varieties) {
            return Err("Invalid dictionary pronunciation registry");
        }
        let mut frameworks = BTreeSet::new();
        if self.proficiency_frameworks.iter().any(|framework| {
            framework.label.trim().is_empty()
                || !frameworks.insert(&framework.code)
                || !valid_registry_entries(&framework.levels)
        }) {
            return Err("Invalid dictionary proficiency registry");
        }
        Ok(())
    }

    pub fn validate_draft(&self, draft: &super::SentenceDraft) -> Result<(), &'static str> {
        self.validate()?;
        if draft.forms().iter().any(|form| !self.admits(form)) {
            return Err("Written form is not in the installed dictionary registry");
        }
        Ok(())
    }

    pub fn validate_assessment(
        &self,
        draft: &super::SentenceDraft,
        assessment: &super::LinguisticAssessment,
    ) -> Result<(), String> {
        self.validate_draft(draft)?;
        assessment.validate(draft).map_err(|error| format!("{error:?}"))?;
        self.validate_analysis(&assessment.analysis).map_err(str::to_owned)
    }
    pub fn validate_analysis(&self, analysis: &super::SentenceAnalysis) -> Result<(), &'static str> {
        self.validate()?;
        let check = |value: &super::Transcription| {
            self.notations.iter().any(|item| item.code == value.notation_code)
                && value.variety_code.as_ref().is_none_or(|code| self.varieties.iter().any(|item| &item.code == code))
        };
        if analysis.pronunciations.iter().any(|item| !check(&item.transcription)) || analysis.vocabulary.iter().any(|item| item.pronunciation.as_ref().is_some_and(|value| !check(value))) {
            return Err("Unregistered pronunciation notation or language variety");
        }
        if analysis.proficiency.iter().any(|item| !self.proficiency_frameworks.iter().any(|framework| framework.code == item.framework_code && framework.levels.iter().any(|level| level.code == item.level_code))) {
            return Err("Unregistered proficiency framework/level pair");
        }
        Ok(())
    }
    pub fn admits(&self, form: &WrittenForm) -> bool {
        form.language_code() == &self.language_code
            && self
                .orthographies
                .iter()
                .any(|item| &item.code == form.orthography_code())
    }
}

fn valid_registry_entries<T: Ord>(entries: &[RegistryEntry<T>]) -> bool {
    let mut codes = BTreeSet::new();
    entries.iter().all(|entry| !entry.label.trim().is_empty() && codes.insert(&entry.code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::*;

    fn form(language: &str, orthography: &str, text: &str) -> WrittenForm {
        WrittenForm::new(
            language.parse().unwrap(),
            orthography.parse().unwrap(),
            text.to_owned(),
        )
        .unwrap()
    }

    #[test]
    fn codes_use_existing_registry_formats() {
        for language in ["cmn", "eng", "jpn", "kor", "ara"] {
            assert!(language.parse::<LanguageCode>().is_ok());
        }
        for language in ["", "zh-Hans", "en", "CMN", "cmn ", "123"] {
            assert!(language.parse::<LanguageCode>().is_err());
        }
        for orthography in ["simplified", "traditional", "standard"] {
            assert!(orthography.parse::<OrthographyCode>().is_ok());
        }
        for orthography in ["", "Hani", "Latn", "../x", "a--b"] {
            assert!(orthography.parse::<OrthographyCode>().is_err());
        }
    }

    #[test]
    fn exact_multilingual_text_and_primary_order_survive() {
        for (language, text) in [
            ("eng", "  Hello!  "),
            ("jpn", "\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}"),
            ("kor", "\u{c548}\u{b155}"),
            ("ara", "\u{645}\u{631}\u{62d}\u{628}\u{627}"),
        ] {
            let draft = SentenceDraft::new(vec![form(language, "standard", text)], None).unwrap();
            assert_eq!(draft.text(), text);
            assert!(
                ValidatedSentence::new(draft, None)
                    .unwrap()
                    .assessment()
                    .is_none()
            );
        }
        let forms = vec![
            form("cmn", "simplified", "\u{5b66}\u{6821}"),
            form("cmn", "traditional", "\u{5b78}\u{6821}"),
        ];
        let draft = SentenceDraft::new(forms.clone(), Some(" school ")).unwrap();
        assert_eq!(draft.forms(), forms);
        assert_eq!(draft.intended_meaning(), Some("school"));
        assert!(SentenceDraft::new(vec![], None).is_err());
        assert!(SentenceDraft::new(vec![forms[0].clone(), forms[0].clone()], None).is_err());
        assert!(
            SentenceDraft::new(
                vec![forms[0].clone(), form("eng", "standard", "school")],
                None
            )
            .is_err()
        );
    }

    #[test]
    fn normalization_is_language_scoped_and_exact_text_is_retained() {
        let mandarin = form("cmn", "simplified", "  \u{6211}  \u{53bb}. ");
        assert_eq!(mandarin.text(), "  \u{6211}  \u{53bb}. ");
        assert_eq!(mandarin.normalized_text(), "\u{6211} \u{53bb}\u{3002}");
        assert_ne!(
            form("eng", "standard", "Hello.").normalized_text(),
            form("eng", "standard", "Hello\u{3002}").normalized_text()
        );
        let long = "x".repeat(501);
        assert!(SentenceDraft::new(vec![form("eng", "standard", &long)], None).is_ok());
    }
}
