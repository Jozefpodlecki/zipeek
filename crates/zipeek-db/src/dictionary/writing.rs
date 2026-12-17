use serde::Deserialize;
use zipeek_core::material::*;


#[derive(Deserialize)]
pub struct DictionaryWritingProfileRow {
    language_code: LanguageCode,
    language_tag: String,
    name: String,
    native_name: String,
    orthographies_json: String,
    notations_json: String,
    varieties_json: String,
    proficiency_json: String,
}

impl DictionaryWritingProfileRow {
    pub fn profile(self) -> Result<DictionaryWritingProfile, String> {
        let profile = DictionaryWritingProfile {
            language_code: self.language_code,
            language_tag: self.language_tag,
            name: self.name,
            native_name: self.native_name,
            notations: serde_json::from_str(&self.notations_json).map_err(|error| error.to_string())?,
            varieties: serde_json::from_str(&self.varieties_json).map_err(|error| error.to_string())?,
            proficiency_frameworks: serde_json::from_str(&self.proficiency_json).map_err(|error| error.to_string())?,
            orthographies: serde_json::from_str(&self.orthographies_json)
                .map_err(|error| error.to_string())?,
        };
        profile.validate().map_err(str::to_owned)?;
        Ok(profile)
    }
}
