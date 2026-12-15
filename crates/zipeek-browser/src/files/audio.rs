use super::{BrowserDownloadError, download_blob};
use js_sys::Uint8Array;
use thiserror::Error;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, Document};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioFormat {
    Wave,
    Flac,
    Mp3,
}

impl AudioFormat {
    fn detect(header: &[u8]) -> Option<Self> {
        if header.len() >= 12
            && (header.starts_with(b"RIFF")
                || header.starts_with(b"RF64")
                || header.starts_with(b"RIFX"))
            && &header[8..12] == b"WAVE"
        {
            Some(Self::Wave)
        } else if header.starts_with(b"fLaC") {
            Some(Self::Flac)
        } else if header.starts_with(b"ID3")
            || (header.len() >= 4
                && header[0] == 0xff
                && header[1] & 0xe0 == 0xe0
                && header[1] & 0x18 != 0x08
                && header[1] & 0x06 == 0x02
                && header[2] & 0xf0 != 0xf0
                && header[2] & 0x0c != 0x0c)
        {
            Some(Self::Mp3)
        } else {
            None
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Wave => "wav",
            Self::Flac => "flac",
            Self::Mp3 => "mp3",
        }
    }

    fn filename(self, stem: &str) -> String {
        let mut safe = String::new();
        for character in stem.chars().filter(|character| !character.is_control()) {
            let character = match character {
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
                character => character,
            };
            if safe.len() + character.len_utf8() > 180 {
                break;
            }
            safe.push(character);
        }
        let safe = safe.trim_matches([' ', '.']);
        let stem = if safe.is_empty() { "audio" } else { safe };
        format!("{stem}.{}", self.extension())
    }
}

#[derive(Debug, Error)]
pub enum AudioDownloadError {
    #[error("Could not read audio file header: {0}")]
    Header(String),
    #[error("Unsupported audio file format (reported media type: {media_type})")]
    UnsupportedFormat { media_type: String },
    #[error(transparent)]
    Download(#[from] BrowserDownloadError),
}

/// Inspect only the header, then download the original Blob without decoding or transcoding.
pub async fn download_audio_blob(
    document: &Document,
    blob: &Blob,
    filename_stem: &str,
) -> Result<(), AudioDownloadError> {
    let header = blob
        .slice_with_f64_and_f64_and_content_type(0.0, 12.0, "")
        .map_err(|error| AudioDownloadError::Header(format!("{error:?}")))?;
    let buffer = JsFuture::from(header.array_buffer())
        .await
        .map_err(|error| AudioDownloadError::Header(format!("{error:?}")))?;
    let bytes = Uint8Array::new(&buffer).to_vec();
    let format = AudioFormat::detect(&bytes).ok_or_else(|| AudioDownloadError::UnsupportedFormat {
        media_type: blob.type_(),
    })?;
    download_blob(document, blob, &format.filename(filename_stem))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::AudioFormat;

    #[test]
    fn detects_supported_headers_without_trusting_media_type() {
        assert_eq!(AudioFormat::detect(b"RIFF\0\0\0\0WAVE"), Some(AudioFormat::Wave));
        assert_eq!(AudioFormat::detect(b"RF64\0\0\0\0WAVE"), Some(AudioFormat::Wave));
        assert_eq!(AudioFormat::detect(b"fLaC"), Some(AudioFormat::Flac));
        assert_eq!(AudioFormat::detect(b"ID3\x04\x00"), Some(AudioFormat::Mp3));
        assert_eq!(AudioFormat::detect(&[0xff, 0xfb, 0x90, 0x64]), Some(AudioFormat::Mp3));
        assert_eq!(AudioFormat::detect(b"RIFF\0\0\0\0WEBP"), None);
        assert_eq!(AudioFormat::detect(b"<html>"), None);
        assert_eq!(AudioFormat::detect(&[0xff, 0xf1, 0x50, 0x80]), None);
        assert_eq!(AudioFormat::detect(b""), None);
    }

    #[test]
    fn retains_unicode_and_sanitizes_filename() {
        assert_eq!(AudioFormat::Flac.filename("研究-yánjiū"), "研究-yánjiū.flac");
        assert_eq!(AudioFormat::Wave.filename(" 词/语:1. "), "词_语_1.wav");
        assert_eq!(AudioFormat::Mp3.filename("..."), "audio.mp3");
    }
}
