use std::{collections::HashSet, path::Path};

use reqwest::Url;
use serde::{Deserialize, Serialize};

use super::error::{DownloadError, Result};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ModelSlot {
    Ai,
    Image,
    Tts,
    Stt,
}

impl ModelSlot {
    pub const ALL: [Self; 4] = [Self::Ai, Self::Image, Self::Tts, Self::Stt];
    pub fn variable(self) -> &'static str {
        match self {
            Self::Ai => "ZIPEEK_AI_MODEL_PATH",
            Self::Image => "ZIPEEK_IMAGE_MODEL_DIR",
            Self::Tts => "ZIPEEK_QWEN_TTS_MODEL",
            Self::Stt => "ZIPEEK_CANDLE_STT_MODEL",
        }
    }

    pub fn service(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Image => "image",
            Self::Tts | Self::Stt => "speech",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelFile {
    pub url: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelPack {
    pub id: String,
    pub revision: String,
    pub name: String,
    pub slot: ModelSlot,
    pub source: String,
    pub license: String,
    pub license_url: String,
    pub hardware: String,
    pub entry: String,
    pub files: Vec<ModelFile>,
}

pub fn relative_path(value: &str) -> Result<()> {
    if value.is_empty()
        || value.contains(['\\', ':'])
        || value.split('/').any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || part.ends_with(['.', ' '])
                || part.starts_with('.')
                || part
                    .chars()
                    .any(|c| c.is_control() || "<>\"|?*".contains(c))
                || matches!(
                    part.split('.')
                        .next()
                        .unwrap_or("")
                        .to_ascii_uppercase()
                        .as_str(),
                    "CON"
                        | "PRN"
                        | "AUX"
                        | "NUL"
                        | "COM1"
                        | "COM2"
                        | "COM3"
                        | "COM4"
                        | "COM5"
                        | "COM6"
                        | "COM7"
                        | "COM8"
                        | "COM9"
                        | "LPT1"
                        | "LPT2"
                        | "LPT3"
                        | "LPT4"
                        | "LPT5"
                        | "LPT6"
                        | "LPT7"
                        | "LPT8"
                        | "LPT9"
                )
        })
    {
        return Err(DownloadError::Invalid(
            "Unsafe model destination path".into(),
        ));
    }
    Ok(())
}

pub fn https_url(value: &str) -> Result<Url> {
    let url =
        Url::parse(value).map_err(|_| DownloadError::Invalid("Invalid download URL".into()))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(DownloadError::Invalid(
            "A credential-free HTTPS URL is required".into(),
        ));
    }
    Ok(url)
}

impl ModelPack {
    pub fn total(&self) -> u64 {
        self.files.iter().map(|file| file.size).sum()
    }

    pub fn validate(&self) -> Result<()> {
        for value in [&self.id, &self.revision] {
            if value.is_empty()
                || value.len() > 80
                || !value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
            {
                return Err(DownloadError::Invalid("Invalid model pack identity".into()));
            }
        }
        https_url(&self.source)?;
        https_url(&self.license_url)?;
        if self.files.is_empty() || self.files.len() > 128 {
            return Err(DownloadError::Invalid("Invalid model file count".into()));
        }
        let mut paths = HashSet::new();
        let mut total = 0u64;
        for file in &self.files {
            relative_path(&file.path)?;
            if !paths.insert(file.path.to_ascii_lowercase())
                || file.size == 0
                || file.size > 100 * 1024 * 1024 * 1024
                || file.sha256.len() != 64
                || !file.sha256.bytes().all(|c| c.is_ascii_hexdigit())
            {
                return Err(DownloadError::Invalid(
                    "Invalid model size, hash or duplicate path".into(),
                ));
            }
            total = total
                .checked_add(file.size)
                .ok_or_else(|| DownloadError::Invalid("Model size overflow".into()))?;
            let url = https_url(&file.url)?;
            if url.host_str() == Some("huggingface.co") {
                let segments: Vec<_> = url.path_segments().into_iter().flatten().collect();
                if segments.len() < 5
                    || segments[2] != "resolve"
                    || segments[3].len() != 40
                    || !segments[3].bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(DownloadError::Invalid(
                        "Hugging Face files must use a full commit revision".into(),
                    ));
                }
            }
        }
        if self.entry != "." {
            relative_path(&self.entry)?;
            if !self
                .files
                .iter()
                .any(|file| Path::new(&file.path) == Path::new(&self.entry))
            {
                return Err(DownloadError::Invalid(
                    "Model entry is absent from pack".into(),
                ));
            }
        }
        Ok(())
    }
}

pub fn bundled() -> Result<Vec<ModelPack>> {
    let packs: Vec<ModelPack> = serde_json::from_str(include_str!("catalog.json"))
        .map_err(|error| DownloadError::Invalid(error.to_string()))?;
    let mut ids = HashSet::new();
    for pack in &packs {
        pack.validate()?;
        if !ids.insert(&pack.id) {
            return Err(DownloadError::Invalid(
                "Duplicate model pack identity".into(),
            ));
        }
    }
    Ok(packs)
}
