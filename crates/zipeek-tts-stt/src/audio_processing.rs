use std::{env, io};

use crate::{
    acoustic_analysis::{measure_waveform, trace_wav, trace_waveform},
    audio_codec::decode_tts_wav,
    candle_tts::waveform::encode_mono_pcm16_wav,
    speech::SpeechError,
};

#[derive(Clone, Copy, Debug)]
pub struct SpeechLoudness {
    enabled: bool,
    target_dbfs: f64,
    maximum_gain_db: f64,
}

impl Default for SpeechLoudness {
    fn default() -> Self {
        Self {
            enabled: true,
            target_dbfs: -22.0,
            maximum_gain_db: 6.0,
        }
    }
}

impl SpeechLoudness {
    pub fn from_env() -> io::Result<Self> {
        let enabled = match env::var("ZIPEEK_TTS_LOUDNESS").as_deref() {
            Ok("conservative") | Err(env::VarError::NotPresent) => true,
            Ok("off") => false,
            _ => {
                return Err(io::Error::other(
                    "ZIPEEK_TTS_LOUDNESS must be conservative or off",
                ));
            }
        };
        Ok(Self {
            enabled,
            target_dbfs: configured_number("ZIPEEK_TTS_TARGET_RMS_DBFS", -22.0, -30.0, -18.0)?,
            maximum_gain_db: configured_number("ZIPEEK_TTS_MAX_GAIN_DB", 6.0, 0.0, 12.0)?,
        })
    }

    pub fn cache_identity(self) -> String {
        format!(
            "speech-loudness-v1:enabled={}:target={}:max-gain={}:peak=-1:gate=-50-relative-35:minimum-active-ms=80:minimum-rms=-45:flac-fixed-block-v1",
            self.enabled, self.target_dbfs, self.maximum_gain_db
        )
    }

    pub fn process(self, samples: &mut [f32], rate: u32) -> Result<f64, &'static str> {
        let before = measure_waveform(samples, rate)?;
        trace_waveform("post_processing_input", samples, rate);
        let mut gain = 1.0;
        if self.enabled
            && before.active_seconds >= 0.08
            && before.active_rms >= 10.0_f64.powf(-45.0 / 20.0)
        {
            let target = 10.0_f64.powf(self.target_dbfs / 20.0);
            let desired = (target / before.active_rms).max(1.0);
            let maximum = 10.0_f64.powf(self.maximum_gain_db / 20.0);
            let peak_limit = 10.0_f64.powf(-1.0 / 20.0) / before.peak;
            gain = desired.min(maximum).min(peak_limit);
            for sample in samples.iter_mut() {
                *sample = (f64::from(*sample) * gain) as f32;
            }
        }
        tracing::debug!(
            enabled = self.enabled,
            gain_db = 20.0 * gain.log10(),
            target_dbfs = self.target_dbfs,
            maximum_gain_db = self.maximum_gain_db,
            "speech loudness processed"
        );
        trace_waveform("post_processing_output", samples, rate);
        Ok(gain)
    }

    pub fn process_wav(self, wav: Vec<u8>) -> Result<Vec<u8>, SpeechError> {
        if !self.enabled {
            trace_wav("post_processing_bypassed", &wav);
            return Ok(wav);
        }
        let (mut samples, rate) = decode_tts_wav(&wav)?;
        let gain = self
            .process(&mut samples, rate)
            .map_err(|error| SpeechError::Inference(error.into()))?;
        if gain == 1.0 {
            return Ok(wav);
        }
        let output = encode_mono_pcm16_wav(&samples, rate)
            .map_err(|_| SpeechError::Inference("speech loudness WAV encoding failed".into()))?;
        trace_wav("processed_wav_encoded", &output);
        Ok(output)
    }
}

fn configured_number(name: &str, default: f64, minimum: f64, maximum: f64) -> io::Result<f64> {
    match env::var(name) {
        Err(env::VarError::NotPresent) => Ok(default),
        Ok(value) => value
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && (minimum..=maximum).contains(value))
            .ok_or_else(|| {
                io::Error::other(format!("{name} must be between {minimum} and {maximum}"))
            }),
        Err(error) => Err(io::Error::other(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn sine(amplitude: f32) -> Vec<f32> {
        (0..2400)
            .map(|i| amplitude * (TAU * 100.0 * i as f32 / 24000.0).sin())
            .collect()
    }

    #[test]
    fn quiet_speech_has_bounded_uniform_gain_and_loud_speech_is_unchanged() {
        let policy = SpeechLoudness::default();
        let original = sine(0.02);
        let mut samples = original.clone();
        let gain = policy.process(&mut samples, 24000).unwrap();
        assert!((20.0 * gain.log10() - 6.0).abs() < 1e-9);
        assert!(
            samples
                .iter()
                .zip(&original)
                .all(
                    |(&after, &before)| (f64::from(after) - f64::from(before) * gain).abs() < 1e-8
                )
        );
        let mut loud = sine(0.4);
        let unchanged = loud.clone();
        assert_eq!(policy.process(&mut loud, 24000).unwrap(), 1.0);
        assert_eq!(loud, unchanged);
    }

    #[test]
    fn silence_noise_dc_and_very_short_clips_are_not_boosted() {
        for mut samples in [
            vec![0.0; 2400],
            vec![0.1; 2400],
            sine(0.0001),
            sine(0.02)[..240].to_vec(),
        ] {
            let original = samples.clone();
            assert_eq!(
                SpeechLoudness::default()
                    .process(&mut samples, 24000)
                    .unwrap(),
                1.0
            );
            assert_eq!(samples, original);
        }
    }

    #[test]
    fn peak_protection_and_disabled_policy() {
        let mut samples = sine(0.02);
        samples[900] = 0.8;
        let gain = SpeechLoudness::default()
            .process(&mut samples, 24000)
            .unwrap();
        assert!(gain < 1.12);
        assert!(samples.iter().all(|sample| sample.abs() <= 0.891251));
        let mut samples = sine(0.02);
        let disabled = SpeechLoudness {
            enabled: false,
            ..SpeechLoudness::default()
        };
        assert_eq!(disabled.process(&mut samples, 24000).unwrap(), 1.0);
        assert_ne!(
            disabled.cache_identity(),
            SpeechLoudness::default().cache_identity()
        );
    }
}
