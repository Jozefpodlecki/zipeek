use serde_json::{Value, json};

use crate::audio_codec::decode_tts_wav;

#[derive(Clone, Debug)]
pub struct WaveformMeasurements {
    pub sample_rate: u32,
    pub samples: usize,
    pub duration_seconds: f64,
    pub peak: f64,
    pub rms: f64,
    pub rms_dbfs: Option<f64>,
    pub dc_offset: f64,
    pub clipping_percent: f64,
    pub leading_silence_seconds: f64,
    pub trailing_silence_seconds: f64,
    pub active_seconds: f64,
    pub active_rms: f64,
    pub active_rms_dbfs: Option<f64>,
    pub peak_to_rms: Option<f64>,
}

fn dbfs(amplitude: f64) -> Option<f64> {
    (amplitude > 0.0).then(|| 20.0 * amplitude.log10())
}

pub fn measure_waveform(
    samples: &[f32],
    sample_rate: u32,
) -> Result<WaveformMeasurements, &'static str> {
    if samples.is_empty() || sample_rate == 0 {
        return Err("waveform measurement requires samples and a sample rate");
    }
    if samples.iter().any(|sample| !sample.is_finite()) {
        return Err("waveform measurement requires finite samples");
    }
    let count = samples.len() as f64;
    let duration_seconds = count / f64::from(sample_rate);
    let dc_offset = samples.iter().map(|&sample| f64::from(sample)).sum::<f64>() / count;
    let peak = samples
        .iter()
        .map(|&sample| f64::from(sample).abs())
        .fold(0.0, f64::max);
    let rms = (samples
        .iter()
        .map(|&sample| f64::from(sample).powi(2))
        .sum::<f64>()
        / count)
        .sqrt();
    let clipped = samples
        .iter()
        .filter(|&&sample| sample.abs() >= 32767.0 / 32768.0)
        .count();
    let frame_samples = (sample_rate as usize / 100).max(1);
    let frame_energy = |frame: &[f32]| {
        frame
            .iter()
            .map(|&sample| (f64::from(sample) - dc_offset).powi(2))
            .sum::<f64>()
    };
    let strongest = samples
        .chunks(frame_samples)
        .map(|frame| (frame_energy(frame) / frame.len() as f64).sqrt())
        .fold(0.0, f64::max);
    let threshold = 10.0_f64
        .powf(-50.0 / 20.0)
        .max(strongest * 10.0_f64.powf(-35.0 / 20.0));
    let mut first = None;
    let mut last = 0;
    let mut active_count = 0;
    let mut active_energy = 0.0;
    for (index, frame) in samples.chunks(frame_samples).enumerate() {
        let energy = frame_energy(frame);
        if (energy / frame.len() as f64).sqrt() >= threshold {
            first.get_or_insert(index * frame_samples);
            last = index * frame_samples + frame.len();
            active_count += frame.len();
            active_energy += energy;
        }
    }
    let active_rms = if active_count == 0 {
        0.0
    } else {
        (active_energy / active_count as f64).sqrt()
    };
    Ok(WaveformMeasurements {
        sample_rate,
        samples: samples.len(),
        duration_seconds,
        peak,
        rms,
        rms_dbfs: dbfs(rms),
        dc_offset,
        clipping_percent: clipped as f64 / count * 100.0,
        leading_silence_seconds: first.map_or(duration_seconds, |offset| {
            offset as f64 / f64::from(sample_rate)
        }),
        trailing_silence_seconds: if first.is_some() {
            (samples.len() - last) as f64 / f64::from(sample_rate)
        } else {
            duration_seconds
        },
        active_seconds: active_count as f64 / f64::from(sample_rate),
        active_rms,
        active_rms_dbfs: dbfs(active_rms),
        peak_to_rms: (rms > 0.0).then(|| peak / rms),
    })
}

impl WaveformMeasurements {
    pub fn to_json(&self) -> Value {
        json!({
            "sample_rate": self.sample_rate, "channels": 1, "samples": self.samples,
            "duration_seconds": self.duration_seconds, "peak": self.peak, "rms": self.rms,
            "rms_dbfs": self.rms_dbfs, "dc_offset": self.dc_offset,
            "clipping_percent": self.clipping_percent,
            "leading_silence_seconds": self.leading_silence_seconds,
            "trailing_silence_seconds": self.trailing_silence_seconds,
            "active_seconds": self.active_seconds, "active_rms": self.active_rms,
            "active_rms_dbfs": self.active_rms_dbfs, "peak_to_rms": self.peak_to_rms,
        })
    }
}

pub fn trace_waveform(boundary: &'static str, samples: &[f32], sample_rate: u32) {
    if !tracing::enabled!(tracing::Level::DEBUG) {
        return;
    }
    match measure_waveform(samples, sample_rate) {
        Ok(stats) => tracing::debug!(
            boundary,
            sample_rate,
            channels = 1,
            samples = stats.samples,
            duration_seconds = stats.duration_seconds,
            peak = stats.peak,
            rms = stats.rms,
            rms_dbfs = stats.rms_dbfs,
            dc_offset = stats.dc_offset,
            clipping_percent = stats.clipping_percent,
            leading_silence_seconds = stats.leading_silence_seconds,
            trailing_silence_seconds = stats.trailing_silence_seconds,
            active_seconds = stats.active_seconds,
            active_rms = stats.active_rms,
            active_rms_dbfs = stats.active_rms_dbfs,
            peak_to_rms = stats.peak_to_rms,
            "speech waveform measured"
        ),
        Err(error) => tracing::debug!(boundary, error, "speech waveform measurement failed"),
    }
}

pub fn trace_wav(boundary: &'static str, wav: &[u8]) {
    if tracing::enabled!(tracing::Level::DEBUG) {
        match decode_tts_wav(wav) {
            Ok((samples, rate)) => trace_waveform(boundary, &samples, rate),
            Err(_) => tracing::debug!(boundary, "speech WAV measurement failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn sine_has_known_rms_crest_and_silence() {
        let mut samples = vec![0.0; 240];
        samples.extend((0..2400).map(|i| 0.5 * (TAU * 100.0 * i as f32 / 24000.0).sin()));
        samples.extend([0.0; 480]);
        let stats = measure_waveform(&samples, 24000).unwrap();
        assert!((stats.active_rms - 0.5 / 2.0_f64.sqrt()).abs() < 1e-6);
        assert!((stats.active_rms_dbfs.unwrap() + 9.0309).abs() < 0.0001);
        assert_eq!(stats.leading_silence_seconds, 0.01);
        assert_eq!(stats.trailing_silence_seconds, 0.02);
        assert_eq!(stats.active_seconds, 0.1);
        assert_eq!(stats.clipping_percent, 0.0);
    }

    #[test]
    fn silence_dc_short_clipping_and_nonfinite_are_explicit() {
        for level in [0.0, 0.4] {
            let stats = measure_waveform(&[level; 10], 24000).unwrap();
            assert_eq!(stats.active_seconds, 0.0);
            assert_eq!(stats.active_rms_dbfs, None);
            assert!((stats.dc_offset - f64::from(level)).abs() < 1e-10);
        }
        let stats = measure_waveform(&[-1.0, 1.0, 0.0, 0.0], 24000).unwrap();
        assert_eq!(stats.clipping_percent, 50.0);
        assert!((stats.peak_to_rms.unwrap() - 2.0_f64.sqrt()).abs() < 1e-10);
        assert!(measure_waveform(&[], 24000).is_err());
        assert!(measure_waveform(&[f32::NAN], 24000).is_err());
        assert!(measure_waveform(&[0.0], 0).is_err());
    }
}
