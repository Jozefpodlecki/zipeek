use crate::candle_tts::qwen::sampling::SynthesisPolicy;
use sha2::{Digest, Sha256};
use std::time::Instant;
use std::{fs, io, io::Read, path::Path};
use zipeek_tts_stt_client::SynthesisProfile;

use crate::speech_workers::ComputeDevice;

const CACHE_VERSION: &str = "zipeek-tts-flac-v2";

#[derive(Clone, Copy)]
pub enum Backend {
    Qwen,
    Espeak,
}

impl Backend {
    fn contract(self) -> &'static str {
        match self {
            Self::Qwen => {
                "qwen3-tts-customvoice-projection-v1:speaker-language-v1:zh-CN:max-375-frames:pcm16-mono-24000"
            }
            Self::Espeak => "espeak-ng:cmn:speed-145:pcm16-mono",
        }
    }
}

#[derive(Clone)]
pub struct CacheKey {
    digest: String,
    persistent: bool,
    filename_stem: String,
    text: String,
    backend_label: &'static str,
    contract: String,
    profile: String,
    asset_identity: Option<String>,
    identity_issue: Option<String>,
}

impl CacheKey {
    pub fn with_processing(mut self, processing: &str) -> Self {
        let mut hash = Sha256::new();
        field(&mut hash, self.digest.as_bytes());
        field(&mut hash, processing.as_bytes());
        self.digest = hex(hash);
        self.filename_stem = format!(
            "{}_{}_{}",
            readable_prefix(&self.text),
            self.backend_label,
            self.digest
        );
        self.contract.push(':');
        self.contract.push_str(processing);
        self
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn filename_stem(&self) -> &str {
        &self.filename_stem
    }

    pub fn metadata(&self) -> Vec<(&str, &str)> {
        vec![
            ("TEXT", &self.text),
            ("LANGUAGE", "zh-CN"),
            ("BACKEND", self.backend_label),
            ("SYNTHESIS_CONTRACT", &self.contract),
            ("SPEECH_PROFILE", &self.profile),
            (
                "ASSET_FINGERPRINT",
                self.asset_identity.as_deref().unwrap_or("memory-only"),
            ),
            ("CACHE_KEY", &self.digest),
        ]
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn backend_label(&self) -> &'static str {
        self.backend_label
    }

    pub fn identity_issue(&self) -> Option<&str> {
        self.identity_issue.as_deref()
    }

    pub fn persistent(&self) -> bool {
        self.persistent
    }
}

#[derive(Default)]
pub struct BackendIdentities {
    qwen: Option<String>,
    espeak: Option<String>,
    qwen_issue: Option<String>,
    espeak_issue: Option<String>,
}

impl BackendIdentities {
    pub fn from_assets(
        qwen_checkpoint: &Path,
        device: ComputeDevice,
        espeak: &Path,
        espeak_data: &Path,
    ) -> Self {
        let qwen = match qwen_checkpoint.parent() {
            Some(root) => fingerprint(Backend::Qwen, || qwen_fingerprint(root, device)),
            None => Err("Qwen checkpoint directory unavailable".into()),
        };
        let espeak_identity =
            fingerprint(Backend::Espeak, || espeak_fingerprint(espeak, espeak_data));
        let (qwen, qwen_issue) = identity_parts(qwen);
        let (espeak, espeak_issue) = identity_parts(espeak_identity);
        Self {
            qwen,
            espeak,
            qwen_issue,
            espeak_issue,
        }
    }

    pub fn key(&self, backend: Backend, text: &str) -> CacheKey {
        self.key_with_profile(backend, text, SynthesisProfile::Pronunciation)
    }

    pub fn key_with_profile(
        &self,
        backend: Backend,
        text: &str,
        profile: SynthesisProfile,
    ) -> CacheKey {
        self.key_with_policy(
            backend,
            text,
            profile,
            SynthesisPolicy::for_profile(profile),
        )
    }

    pub fn key_with_policy(
        &self,
        backend: Backend,
        text: &str,
        profile: SynthesisProfile,
        policy: SynthesisPolicy,
    ) -> CacheKey {
        let contract = match backend {
            Backend::Qwen => format!(
                "{}:{profile:?}:{}",
                backend.contract(),
                policy.cache_identity()
            ),
            Backend::Espeak => backend.contract().to_owned(),
        };
        let identity = match backend {
            Backend::Qwen => self.qwen.as_deref(),
            Backend::Espeak => self.espeak.as_deref(),
        };
        let identity_issue = match backend {
            Backend::Qwen => self.qwen_issue.clone(),
            Backend::Espeak => self.espeak_issue.clone(),
        };
        let mut hash = Sha256::new();
        field(&mut hash, CACHE_VERSION.as_bytes());
        field(&mut hash, contract.as_bytes());
        if matches!(backend, Backend::Espeak) {
            field(&mut hash, format!("{profile:?}").as_bytes());
        }
        field(&mut hash, identity.unwrap_or("memory-only").as_bytes());
        field(&mut hash, text.as_bytes());
        let digest = hex(hash);
        let prefix = readable_prefix(text);
        let backend_label = match backend {
            Backend::Qwen => "qwen",
            Backend::Espeak => "espeak",
        };
        let filename_stem = format!("{prefix}_{backend_label}_{digest}");
        CacheKey {
            digest,
            filename_stem,
            text: text.to_owned(),
            backend_label,
            contract,
            profile: format!("{profile:?}"),
            asset_identity: identity.map(str::to_owned),
            identity_issue,
            persistent: identity.is_some(),
        }
    }
}

fn readable_prefix(text: &str) -> String {
    let mut prefix = String::new();
    for ch in text.chars().take(16) {
        let safe = if ch.is_alphanumeric() { ch } else { '_' };
        if prefix.len() + safe.len_utf8() > 48 {
            break;
        }
        prefix.push(safe);
    }
    let trimmed = prefix.trim_matches('_');
    if trimmed.is_empty() {
        "text".into()
    } else {
        trimmed.into()
    }
}

fn identity_parts(result: Result<String, String>) -> (Option<String>, Option<String>) {
    match result {
        Ok(identity) => (Some(identity), None),
        Err(error) => (None, Some(error)),
    }
}

fn fingerprint(
    backend: Backend,
    read: impl FnOnce() -> io::Result<String>,
) -> Result<String, String> {
    let started = Instant::now();
    tracing::info!(
        backend = backend.contract(),
        "fingerprinting TTS cache assets"
    );
    match read() {
        Ok(identity) => {
            tracing::info!(
                backend = backend.contract(),
                elapsed_ms = started.elapsed().as_millis() as u64,
                "TTS cache assets fingerprinted"
            );
            Ok(identity)
        }
        Err(error) => {
            tracing::warn!(backend = backend.contract(), %error, "TTS backend disk cache disabled");
            Err(error.to_string().chars().take(200).collect())
        }
    }
}

fn qwen_fingerprint(root: &Path, device: ComputeDevice) -> io::Result<String> {
    let mut hash = Sha256::new();
    field(&mut hash, device.as_str().as_bytes());
    for name in [
        "model.safetensors",
        "config.json",
        "generation_config.json",
        "vocab.json",
        "merges.txt",
        "tokenizer_config.json",
        "preprocessor_config.json",
        "speech_tokenizer/model.safetensors",
        "speech_tokenizer/config.json",
        "speech_tokenizer/preprocessor_config.json",
    ] {
        file(&mut hash, name.as_bytes(), &root.join(name))?;
    }
    Ok(hex(hash))
}

fn espeak_fingerprint(executable: &Path, data: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    file(&mut hash, b"espeak-ng", executable)?;
    let root = data.join("espeak-ng-data");
    tree(&mut hash, &root, &root)?;
    Ok(hex(hash))
}

fn tree(hash: &mut Sha256, root: &Path, directory: &Path) -> io::Result<()> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            tree(hash, root, &path)?;
        } else if kind.is_file() || (kind.is_symlink() && path.is_file()) {
            let relative = path.strip_prefix(root).map_err(io::Error::other)?;
            let name = relative.to_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "non-UTF-8 TTS asset name")
            })?;
            file(hash, name.replace('\\', "/").as_bytes(), &path)?;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported TTS asset",
            ));
        }
    }
    Ok(())
}

fn file(hash: &mut Sha256, name: &[u8], path: &Path) -> io::Result<()> {
    let mut file = fs::File::open(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    let mut content = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        content.update(&buffer[..count]);
    }
    field(hash, name);
    field(hash, &content.finalize());
    Ok(())
}

fn field(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}

fn hex(hash: Sha256) -> String {
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_filenames_preserve_identity_and_are_path_safe() {
        let ids = BackendIdentities::default();
        let key = ids.key(Backend::Qwen, "隆重");
        assert_eq!(key.filename_stem(), format!("隆重_qwen_{}", key.digest()));
        let unsafe_key = ids.key(Backend::Espeak, "../CON:*?\\/你好");
        assert!(
            !unsafe_key
                .filename_stem()
                .contains(['/', '\\', ':', '*', '?'])
        );
        assert!(unsafe_key.filename_stem().ends_with(unsafe_key.digest()));
        assert!(
            ids.key(Backend::Qwen, &"隆".repeat(100))
                .filename_stem()
                .len()
                <= 130
        );
    }

    #[test]
    fn keys_separate_text_backend_and_asset_identity() {
        let identities = BackendIdentities {
            qwen: Some("first-model".into()),
            espeak: Some("espeak-data".into()),
            ..BackendIdentities::default()
        };
        let first = identities.key(Backend::Qwen, "你好");
        assert_eq!(
            first.digest(),
            identities.key(Backend::Qwen, "你好").digest()
        );
        assert_ne!(
            first.digest(),
            identities.key(Backend::Qwen, "你好！").digest()
        );
        assert_ne!(
            first.digest(),
            identities.key(Backend::Espeak, "你好").digest()
        );
        let revised = BackendIdentities {
            qwen: Some("second-model".into()),
            espeak: None,
            ..BackendIdentities::default()
        };
        assert_ne!(first.digest(), revised.key(Backend::Qwen, "你好").digest());
        assert_ne!(
            first.digest(),
            BackendIdentities::default()
                .key(Backend::Qwen, "你好")
                .digest()
        );
        assert!(first.persistent());
        assert!(
            !BackendIdentities::default()
                .key(Backend::Qwen, "你好")
                .persistent()
        );
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;
    use crate::audio_processing::SpeechLoudness;

    #[test]
    fn processing_separates_derivatives_for_both_backends() {
        let identities = BackendIdentities::default();
        for backend in [Backend::Qwen, Backend::Espeak] {
            let raw = identities.key(backend, "你好");
            let processed = raw
                .clone()
                .with_processing(&SpeechLoudness::default().cache_identity());
            assert_ne!(raw.digest(), processed.digest());
            assert_ne!(
                processed.digest(),
                raw.clone().with_processing("off").digest()
            );
            assert_eq!(
                processed.digest(),
                raw.with_processing(&SpeechLoudness::default().cache_identity())
                    .digest()
            );
            assert!(
                processed
                    .metadata()
                    .iter()
                    .any(|(name, value)| *name == "SYNTHESIS_CONTRACT"
                        && value.contains("speech-loudness-v1"))
            );
        }
    }

    #[test]
    fn neural_speakers_have_distinct_cache_identity() {
        use crate::candle_tts::qwen::config::Speaker;
        let identities = BackendIdentities::default();
        let profile = SynthesisProfile::Pronunciation;
        let mut digests = std::collections::BTreeSet::new();
        for speaker in Speaker::ALL {
            let mut policy = SynthesisPolicy::for_profile(profile);
            policy.speaker = speaker;
            assert!(
                digests.insert(
                    identities
                        .key_with_policy(Backend::Qwen, "无色", profile, policy)
                        .digest()
                        .to_owned()
                )
            );
        }
    }

    #[test]
    fn neural_profiles_have_distinct_cache_identity() {
        let identities = BackendIdentities::default();
        let pronunciation = identities.key(Backend::Qwen, "无色");
        let expressive =
            identities.key_with_profile(Backend::Qwen, "无色", SynthesisProfile::Expressive);
        assert_ne!(pronunciation.digest(), expressive.digest());
        assert_eq!(
            pronunciation.digest(),
            identities
                .key_with_profile(Backend::Qwen, "无色", SynthesisProfile::Pronunciation)
                .digest()
        );
    }
}
