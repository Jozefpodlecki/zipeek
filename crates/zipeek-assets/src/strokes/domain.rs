use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

pub use crate::inputs::SourceFile;

use super::StrokeSourceError;

pub const HANZI_WRITER_REPOSITORY: &str = "https://github.com/chanind/hanzi-writer-data.git";
const HANZI_WRITER_REVISION_URL: &str = "https://github.com/chanind/hanzi-writer-data/tree/";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct HanziCharacter(char);

impl HanziCharacter {
    pub fn from_path(path: &Path) -> Result<Self, StrokeSourceError> {
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .ok_or_else(|| StrokeSourceError::Invalid("Invalid source filename".to_owned()))?;
        let mut characters = name.chars();
        let character = characters
            .next()
            .ok_or_else(|| StrokeSourceError::Invalid("Empty source filename".to_owned()))?;

        if characters.next().is_some() || path.extension().is_none_or(|ext| ext != "json") {
            return Err(StrokeSourceError::Invalid(format!(
                "Expected one Han character in source filename: {name}"
            )));
        }

        Self::new(character).ok_or_else(|| {
            StrokeSourceError::Invalid(format!(
                "Expected one Han character in source filename: {name}"
            ))
        })
    }

    fn new(character: char) -> Option<Self> {
        let scalar = character as u32;
        let valid = matches!(
            scalar,
            0x2E80..=0x2EFF
                | 0x2F00..=0x2FDF
                | 0x3007
                | 0x31C0..=0x31EF
                | 0x3400..=0x4DBF
                | 0x4E00..=0x9FFF
                | 0xF900..=0xFAFF
                | 0x20000..=0x2FA1F
                | 0x30000..=0x3347F
        );
        valid.then_some(Self(character))
    }

    pub fn as_char(self) -> char {
        self.0
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(try_from = "String")]
pub struct StrokePath(String);

impl TryFrom<String> for StrokePath {
    type Error = &'static str;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        if path.trim().is_empty() || path.len() > 100_000 {
            return Err("Stroke path must contain 1 to 100,000 bytes");
        }
        if !path.bytes().all(|byte| {
            byte.is_ascii_digit()
                || byte.is_ascii_whitespace()
                || b".,+-MmLlHhVvCcSsQqTtAaZzEe".contains(&byte)
        }) {
            return Err("Stroke path contains unsupported characters");
        }

        Ok(Self(path))
    }
}

impl StrokePath {
    #[cfg(test)]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(try_from = "Vec<[f64; 2]>")]
pub struct StrokeMedian(Vec<[f64; 2]>);

impl TryFrom<Vec<[f64; 2]>> for StrokeMedian {
    type Error = &'static str;

    fn try_from(points: Vec<[f64; 2]>) -> Result<Self, Self::Error> {
        if !(2..=10_000).contains(&points.len()) {
            return Err("Stroke median must contain 2 to 10,000 points");
        }
        if points.iter().any(|[x, y]| {
            !x.is_finite()
                || !y.is_finite()
                || !(0.0..=1024.0).contains(x)
                || !(-124.0..=900.0).contains(y)
        }) {
            return Err("Stroke median contains invalid coordinates");
        }

        Ok(Self(points))
    }
}

impl StrokeMedian {
    #[cfg(test)]
    pub fn points(&self) -> &[[f64; 2]] {
        &self.0
    }
}

#[derive(Deserialize)]
pub struct StrokeReference {
    pub strokes: Vec<StrokePath>,
    pub medians: Vec<StrokeMedian>,
}

pub struct StrokeRecord {
    pub character: HanziCharacter,
    pub reference: StrokeReference,
}

impl StrokeRecord {
    pub fn parse(
        character: HanziCharacter,
        bytes: &[u8],
    ) -> Result<Self, StrokeSourceError> {
        let reference: StrokeReference = serde_json::from_slice(bytes)?;
        let count = reference.strokes.len();
        if count == 0 || count > 100 || reference.medians.len() != count {
            return Err(StrokeSourceError::Invalid(format!(
                "Invalid stroke count for {}",
                character.as_char()
            )));
        }
        Ok(Self {
            character,
            reference,
        })
    }
}

#[derive(Deserialize)]
pub struct SourceIndex {
    pub repository: String,
    pub revision: String,
    pub files: Vec<SourceFile>,
    pub license: SourceFile,
}

impl SourceIndex {
    pub fn validate(&self) -> Result<(), StrokeSourceError> {
        if self.revision.len() != 40
            || !self.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
            || self.repository != HANZI_WRITER_REPOSITORY
        {
            return Err(StrokeSourceError::Invalid(
                "Invalid source identity".to_owned(),
            ));
        }
        if self.files.is_empty() || self.license.path != "ARPHICPL.TXT" {
            return Err(StrokeSourceError::Invalid(
                "Empty source inventory or invalid licence path".into(),
            ));
        }
        for file in &self.files {
            let path = Path::new(&file.path);
            if path.components().count() != 2
                || !path.starts_with("data")
                || !path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                return Err(StrokeSourceError::Invalid(format!(
                    "Invalid indexed path: {}",
                    file.path
                )));
            }
            HanziCharacter::from_path(path)?;
        }
        for file in self.files.iter().chain(std::iter::once(&self.license)) {
            if file.size_bytes == 0
                || file.sha256.len() != 64
                || !file.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(StrokeSourceError::Invalid(format!(
                    "Invalid indexed checksum or size: {}",
                    file.path
                )));
            }
        }
        Ok(())
    }

    pub fn source_id(&self) -> String {
        format!("hanzi-writer-{}", self.revision)
    }

    pub fn provenance_url(&self) -> String {
        format!("{HANZI_WRITER_REVISION_URL}{}", self.revision)
    }
}
