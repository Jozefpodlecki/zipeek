use serde::Deserialize;
use zipeek_core::material::*;

pub const DICTIONARY_WRITING_PROFILE: &str = r#"
SELECT language_code, language_tag, name, native_name,
    COALESCE((SELECT to_json(list(struct_pack(code := o.code, label := o.label) ORDER BY o.code))::VARCHAR
    FROM orthographies o), '[]') AS orthographies_json
FROM dictionary_language WHERE id = 1
"#;

#[derive(Deserialize)]
pub struct DictionaryWritingProfileRow {
    language_code: LanguageCode,
    language_tag: String,
    name: String,
    native_name: String,
    orthographies_json: String,
}

impl DictionaryWritingProfileRow {
    pub fn profile(self) -> Result<DictionaryWritingProfile, String> {
        let profile = DictionaryWritingProfile {
            language_code: self.language_code,
            language_tag: self.language_tag,
            name: self.name,
            native_name: self.native_name,
            orthographies: serde_json::from_str(&self.orthographies_json)
                .map_err(|error| error.to_string())?,
        };
        profile.validate().map_err(str::to_owned)?;
        Ok(profile)
    }
}
