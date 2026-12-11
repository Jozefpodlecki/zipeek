//! Descriptive CPU analysis of the existing 16 kHz mono STT input.
//! Pitch estimates are not phoneme alignment, Mandarin tone labels or scores.

use crate::speech::MAX_AUDIO_SAMPLES;
use zipeek_tts_stt_client::acoustic_protocol::{AcousticMeasurements, PitchFrame, FRAME_MS};

const SAMPLE_RATE: usize = 16_000;
const FRAME_SAMPLES: usize = SAMPLE_RATE * FRAME_MS as usize / 1000;
const HOP_SAMPLES: usize = FRAME_SAMPLES;
const COMPARISON_SAMPLES: usize = FRAME_SAMPLES / 2;
const MIN_LAG: usize = SAMPLE_RATE / 500;
const MAX_LAG: usize = SAMPLE_RATE / 60;
const MIN_RMS: f64 = 0.008;
const PERIODICITY_THRESHOLD: f64 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisError {
    InvalidLength,
    InvalidSample,
}

/// Samples must be finite normalized mono PCM at 16 kHz, as returned by
/// the existing STT decoder. Analysis is bounded by the STT duration limit.
pub fn measure_stt_pcm(samples: &[f32]) -> Result<AcousticMeasurements, AnalysisError> {
    if samples.is_empty() || samples.len() > MAX_AUDIO_SAMPLES {
        return Err(AnalysisError::InvalidLength);
    }
    let mut energy = 0.0_f64;
    let mut peak = 0.0_f32;
    let mut near_full_scale = 0_usize;
    for &sample in samples {
        if !sample.is_finite() || !(-1.0..=1.0).contains(&sample) {
            return Err(AnalysisError::InvalidSample);
        }
        energy += f64::from(sample).powi(2);
        peak = peak.max(sample.abs());
        if sample.abs() >= 0.999 {
            near_full_scale += 1;
        }
    }
    let pitch = samples
        .windows(FRAME_SAMPLES)
        .step_by(HOP_SAMPLES)
        .enumerate()
        .map(|(index, frame)| PitchFrame {
            center_ms: ((index * HOP_SAMPLES + FRAME_SAMPLES / 2) * 1000 / SAMPLE_RATE) as u32,
            frequency_hz: estimate_pitch(frame),
        })
        .collect();
    Ok(AcousticMeasurements {
        duration_ms: (samples.len() * 1000 / SAMPLE_RATE) as u32,
        rms: (energy / samples.len() as f64).sqrt() as f32,
        peak,
        near_full_scale_fraction: near_full_scale as f32 / samples.len() as f32,
        pitch,
    })
}

/// YIN-style cumulative mean normalized difference. Use a fixed comparison
/// window at every lag and the first qualifying minimum to avoid choosing
/// longer multiples of the fundamental period. Thresholds are provisional.
fn estimate_pitch(frame: &[f32]) -> Option<f32> {
    let mean = frame.iter().map(|&x| f64::from(x)).sum::<f64>() / frame.len() as f64;
    let variance = frame.iter().map(|&x| (f64::from(x) - mean).powi(2)).sum::<f64>()
        / frame.len() as f64;
    if variance.sqrt() < MIN_RMS {
        return None;
    }
    let mut normalized = [1.0_f64; MAX_LAG + 2];
    let mut cumulative = 0.0;
    for lag in 1..=MAX_LAG + 1 {
        let difference = (0..COMPARISON_SAMPLES)
            .map(|i| (f64::from(frame[i]) - f64::from(frame[i + lag])).powi(2))
            .sum::<f64>();
        cumulative += difference;
        if cumulative > f64::EPSILON {
            normalized[lag] = difference * lag as f64 / cumulative;
        }
    }
    let lag = (MIN_LAG..=MAX_LAG).find(|&lag| {
        normalized[lag] < PERIODICITY_THRESHOLD
            && normalized[lag] <= normalized[lag - 1]
            && normalized[lag] <= normalized[lag + 1]
    })?;
    Some(SAMPLE_RATE as f32 / lag as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_periodic_signal_without_assigning_tones() {
        for hz in [100.0_f32, 200.0, 400.0] {
            let samples: Vec<_> = (0..SAMPLE_RATE / 5)
                .map(|i| 0.3 * (std::f32::consts::TAU * hz * i as f32 / SAMPLE_RATE as f32).sin())
                .collect();
            let analysis = measure_stt_pcm(&samples).unwrap();
            assert_eq!(analysis.duration_ms, 200);
            assert!(!analysis.pitch.is_empty());
            for frame in analysis.pitch {
                assert!((frame.frequency_hz.unwrap() - hz).abs() < 5.0);
            }
        }
    }

    #[test]
    fn silence_and_dc_are_not_voiced() {
        for level in [0.0, 0.4] {
            let analysis = measure_stt_pcm(&[level; FRAME_SAMPLES]).unwrap();
            assert_eq!(analysis.pitch[0].frequency_hz, None);
        }
    }

    #[test]
    fn validates_input_and_reports_quality_measurements() {
        assert_eq!(measure_stt_pcm(&[]), Err(AnalysisError::InvalidLength));
        assert_eq!(measure_stt_pcm(&[f32::NAN]), Err(AnalysisError::InvalidSample));
        assert_eq!(measure_stt_pcm(&[1.1]), Err(AnalysisError::InvalidSample));
        let short = measure_stt_pcm(&[1.0, -1.0, 0.0, 0.0]).unwrap();
        assert_eq!(short.peak, 1.0);
        assert_eq!(short.near_full_scale_fraction, 0.5);
        assert!(short.pitch.is_empty());
    }
}
