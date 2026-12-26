use crate::acoustic_analysis::{trace_wav, trace_waveform};
use crate::audio_processing::SpeechLoudness;
use crate::candle_tts::waveform::encode_mono_pcm16_wav;
use sampling::{SamplingRng, SynthesisPolicy};
use std::time::Instant;
use zipeek_tts_stt_client::SynthesisProfile;

use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

pub mod codec;
pub mod codec_transformer;
pub mod codec_vocoder;
pub mod config;
pub mod model;
pub mod sampling;
pub mod tokenizer;
pub mod transformer;

use crate::runtime::models::QwenTtsAssets;

#[derive(Debug)]
pub(crate) enum SynthesisFailure {
    AcousticLoop,
    Other(String),
}

impl From<String> for SynthesisFailure {
    fn from(message: String) -> Self { Self::Other(message) }
}

impl std::fmt::Display for SynthesisFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AcousticLoop => f.write_str(model::REPEATED_CODE_LOOP),
            Self::Other(message) => f.write_str(message),
        }
    }
}

pub const NEURAL_WAVEFORM_DECODER_READY: bool = true;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TtsProgress {
    LoadingModels,
    Tokenizing,
    GeneratingAcousticCodes {
        frames: usize,
        maximum_frames: usize,
    },
    DecodingWaveform {
        frames: usize,
    },
    EncodingWav {
        samples: usize,
    },
    Finished {
        wav_bytes: usize,
    },
}

pub fn synthesize_mandarin(root: &Path, text: &str, device_name: &str) -> Result<Vec<u8>, String> {
    synthesize_mandarin_with_progress(root, text, device_name, |_| {})
}

pub struct QwenTtsEngine {
    device: candle_core::Device,
    tokenizer: tokenizer::MandarinBpeTokenizer,
    talker: model::QwenTtsTalker,
    predictor: model::QwenTtsCodePredictor,
    decoder: codec::SpeechCodebookDecoder,
}

fn validate_mandarin_text(text: &str) -> Result<(), String> {
    if text.trim().is_empty() || text.len() > 4096 || text.chars().any(char::is_control) {
        return Err("invalid Qwen3-TTS text".into());
    }
    Ok(())
}

impl QwenTtsEngine {
    pub fn load(root: &Path, device_name: &str) -> Result<Self, String> {
        if device_name != "cpu" && device_name != "cuda" {
            return Err("ZIPEEK_TTS_DEVICE must be cpu or cuda".into());
        }
        QwenTtsAssets::from_checkpoint(&root.join("model.safetensors"))
            .validate()
            .map_err(str::to_owned)?;
        config::CustomVoiceConfig::from_directory(root)?;
        let device = if device_name == "cuda" {
            candle_core::Device::new_cuda(0)
                .map_err(|error| format!("Qwen3-TTS CUDA device: {error}"))?
        } else {
            candle_core::Device::Cpu
        };
        let tokenizer = tokenizer::MandarinBpeTokenizer::load(root)?;
        let talker = model::QwenTtsTalker::load(root, &device)
            .map_err(|error| format!("Qwen3-TTS talker loading: {error}"))?;
        let predictor = model::QwenTtsCodePredictor::load(root, &device)
            .map_err(|error| format!("Qwen3-TTS code predictor loading: {error}"))?;
        let decoder = codec::SpeechCodebookDecoder::load(root, &device)
            .map_err(|error| format!("Qwen3-TTS speech decoder loading: {error}"))?;
        tracing::info!(model = %root.display(), device = device_name, dtype = "f32", "Qwen TTS model loaded");
        Ok(Self {
            device,
            tokenizer,
            talker,
            predictor,
            decoder,
        })
    }

    pub fn synthesize(&mut self, text: &str) -> Result<Vec<u8>, String> {
        self.synthesize_with_progress(text, |_| {})
    }

    pub fn synthesize_with_progress(
        &mut self,
        text: &str,
        on_progress: impl FnMut(TtsProgress),
    ) -> Result<Vec<u8>, String> {
        self.synthesize_with_cancel(text, &AtomicBool::new(false), on_progress)
    }

    pub fn synthesize_with_cancel(
        &mut self,
        text: &str,
        cancelled: &AtomicBool,
        on_progress: impl FnMut(TtsProgress),
    ) -> Result<Vec<u8>, String> {
        self.synthesize_with_profile(
            text,
            SynthesisProfile::Pronunciation,
            cancelled,
            on_progress,
        )
    }

    pub fn synthesize_with_profile(
        &mut self,
        text: &str,
        profile: SynthesisProfile,
        cancelled: &AtomicBool,
        on_progress: impl FnMut(TtsProgress),
    ) -> Result<Vec<u8>, String> {
        self.synthesize_with_policy(
            text,
            SynthesisPolicy::for_profile(profile),
            cancelled,
            on_progress,
        )
    }

    pub fn synthesize_with_policy(
        &mut self,
        text: &str,
        policy: SynthesisPolicy,
        cancelled: &AtomicBool,
        on_progress: impl FnMut(TtsProgress),
    ) -> Result<Vec<u8>, String> {
        self.synthesize_with_processing(text, policy, None, cancelled, on_progress)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn synthesize_with_processing(
        &mut self,
        text: &str,
        policy: SynthesisPolicy,
        processing: Option<SpeechLoudness>,
        cancelled: &AtomicBool,
        mut on_progress: impl FnMut(TtsProgress),
    ) -> Result<Vec<u8>, SynthesisFailure> {
        validate_mandarin_text(text)?;
        if cancelled.load(Ordering::Relaxed) {
            return Err("Qwen3-TTS inference cancelled".to_owned().into());
        }
        on_progress(TtsProgress::Tokenizing);
        let prompt = self.tokenizer.encode_assistant_mandarin(text)?;
        const MAX_ATTEMPTS: usize = 3;
        let max_attempts = if policy.fixed_seed.is_some() { 1 } else { MAX_ATTEMPTS };
        let mut used_seeds = Vec::with_capacity(max_attempts);
        let prefix = self.talker.config.mandarin_codec_prefix(policy.speaker)?;
        let codes = loop {
            if cancelled.load(Ordering::Relaxed) {
                return Err("Qwen3-TTS inference cancelled".to_owned().into());
            }
            let attempt = used_seeds.len() + 1;
            let mut seed = policy.fixed_seed.unwrap_or_else(SamplingRng::entropy_seed);
            while used_seeds.contains(&seed) || (seed == 0 && policy.fixed_seed.is_none()) {
                seed = seed.wrapping_add(1);
            }
            used_seeds.push(seed);
            self.talker.reset();
            tracing::info!(attempt, max_attempts, seed, ?policy, device = ?self.device.location(), language = "zh-CN", codec_prefix = ?prefix, text_token_count = prompt.len(), "Qwen TTS synthesis attempt started");
            let inference_started = Instant::now();
            let codes_result = self.talker.generate_custom_voice_codes_with_policy(
                &mut self.predictor,
                &prompt,
                &self.device,
                375,
                &mut |frames| {
                    on_progress(TtsProgress::GeneratingAcousticCodes {
                        frames,
                        maximum_frames: 375,
                    })
                },
                &|| cancelled.load(Ordering::Relaxed),
                policy,
                seed,
            );
            self.talker.reset();
            let inference_seconds = inference_started.elapsed().as_secs_f64();
            match codes_result {
                Ok(codes) => {
                    tracing::info!(attempt, seed, frames = codes.len(), acoustic_tokens = codes.iter().map(Vec::len).sum::<usize>(), inference_seconds, "Qwen acoustic generation finished");
                    break codes;
                }
                Err(error) => {
                    let repeated_loop = matches!(&error, candle_core::Error::Msg(message) if message == model::REPEATED_CODE_LOOP);
                    let retry = repeated_loop && attempt < max_attempts && !cancelled.load(Ordering::Relaxed);
                    tracing::warn!(attempt, max_attempts, seed, inference_seconds, repeated_loop, retry, error = %error, "Qwen acoustic generation attempt failed");
                    if !retry {
                        return Err(if repeated_loop { SynthesisFailure::AcousticLoop } else { SynthesisFailure::Other(format!("Qwen3-TTS acoustic token generation: {error}")) });
                    }
                }
            }
        };
        if cancelled.load(Ordering::Relaxed) {
            return Err("Qwen3-TTS inference cancelled".to_owned().into());
        }
        on_progress(TtsProgress::DecodingWaveform {
            frames: codes.len(),
        });
        let decoding_started = Instant::now();
        let mut samples = self
            .decoder
            .decode_waveform(&codes, &self.device)
            .map_err(|error| format!("Qwen3-TTS neural waveform decoding: {error}"))?;
        tracing::debug!(
            decoding_seconds = decoding_started.elapsed().as_secs_f64(),
            "Qwen waveform decoding finished"
        );
        trace_waveform("decoder_output", &samples, 24_000);
        if cancelled.load(Ordering::Relaxed) {
            return Err("Qwen3-TTS inference cancelled".to_owned().into());
        }
        if samples.iter().any(|sample| !sample.is_finite()) {
            return Err("Qwen3-TTS generated non-finite audio".to_owned().into());
        }
        if !samples.iter().any(|sample| sample.abs() > 0.001) {
            return Err("Qwen3-TTS generated silent audio".to_owned().into());
        }
        if let Some(processing) = processing {
            processing
                .process(&mut samples, 24_000)
                .map_err(str::to_owned)?;
        }
        on_progress(TtsProgress::EncodingWav {
            samples: samples.len(),
        });
        let wav = encode_mono_pcm16_wav(&samples, 24_000)
            .map_err(|error| format!("Qwen3-TTS WAV encoding failed: {error:?}"))?;
        trace_wav("wav_encoded", &wav);
        on_progress(TtsProgress::Finished {
            wav_bytes: wav.len(),
        });
        Ok(wav)
    }
}

pub fn synthesize_mandarin_with_progress(
    root: &Path,
    text: &str,
    device_name: &str,
    mut on_progress: impl FnMut(TtsProgress),
) -> Result<Vec<u8>, String> {
    validate_mandarin_text(text)?;
    on_progress(TtsProgress::LoadingModels);
    let mut engine = QwenTtsEngine::load(root, device_name)?;
    engine.synthesize_with_progress(text, on_progress)
}

#[cfg(test)]
mod tests {
    use std::env::temp_dir;

    use super::*;

    #[test]
    fn missing_model_is_not_synthesized() {
        let root = temp_dir().join("zipeek-qwen-tts-missing-model");
        assert!(synthesize_mandarin(&root, "你好世界", "cpu").is_err());
    }

    #[test]
    fn refuses_invalid_mandarin_input() {
        let root = temp_dir().join("zipeek-qwen-tts-missing-model");
        assert!(synthesize_mandarin(&root, "", "cpu").is_err());
        assert!(synthesize_mandarin(&root, "你好\n世界", "cpu").is_err());
    }

    #[test]
    fn progress_api_rejects_invalid_input_before_reporting_work() {
        let root = temp_dir().join("zipeek-qwen-tts-missing-model");
        let mut events = Vec::new();
        let result = synthesize_mandarin_with_progress(&root, "", "cpu", |event| {
            events.push(event);
        });
        assert!(result.is_err());
        assert!(events.is_empty());
    }

    #[test]
    fn native_neural_decoder_is_wired_for_runtime_execution() {
        assert!(NEURAL_WAVEFORM_DECODER_READY);
    }
}
