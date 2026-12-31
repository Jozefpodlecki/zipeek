use std::{collections::BTreeSet, f32::consts::PI};

use crate::{
    acoustic_analysis::measure_stt_pcm,
    audio_codec::{InputFormat, decode_for_stt},
    candle_stt::frontend::{HOP_SIZE, MEL_BINS, extract_qwen_features},
    speech::SpeechError,
};
use zipeek_tts_stt_client::pronunciation_protocol::*;

struct Frame {
    spectrum: [f32; 12],
    pitch: Option<f32>,
    time_ms: u32,
}

fn features(samples: &[f32]) -> Result<Vec<Frame>, UnavailableReason> {
    let quality = measure_stt_pcm(samples).map_err(|_| UnavailableReason::Reference)?;
    if quality.rms < 0.008 {
        return Err(UnavailableReason::TooQuiet);
    }
    if quality.near_full_scale_fraction > 0.01 {
        return Err(UnavailableReason::Clipped);
    }
    let active: Vec<_> = samples
        .chunks(640)
        .enumerate()
        .filter_map(|(index, frame)| {
            let energy =
                frame.iter().map(|sample| sample * sample).sum::<f32>() / frame.len() as f32;
            (energy.sqrt() >= (quality.rms * 0.12).max(0.004)).then_some(index)
        })
        .collect();
    let (Some(&first), Some(&last)) = (active.first(), active.last()) else {
        return Err(UnavailableReason::TooQuiet);
    };
    if last.saturating_sub(first) < 3 {
        return Err(UnavailableReason::TooShort);
    }
    let mel = extract_qwen_features(samples).map_err(|_| UnavailableReason::Reference)?;
    let mut frames = Vec::new();
    for index in first..=last {
        let center = (index * 640 + 320).min(samples.len().saturating_sub(HOP_SIZE));
        let mel_index = (center / HOP_SIZE).min(mel.valid_frames - 1);
        let mut spectrum = [0.0; 12];
        for (coefficient, value) in spectrum.iter_mut().enumerate() {
            *value = (0..MEL_BINS)
                .map(|band| {
                    mel.values[band * mel.padded_frames + mel_index]
                        * (PI * (coefficient + 1) as f32 * (band as f32 + 0.5) / MEL_BINS as f32)
                            .cos()
                })
                .sum::<f32>()
                / MEL_BINS as f32;
        }
        let norm = spectrum
            .iter()
            .map(|value| value * value)
            .sum::<f32>()
            .sqrt()
            .max(1e-6);
        for value in &mut spectrum {
            *value /= norm;
        }
        frames.push(Frame {
            spectrum,
            pitch: quality
                .pitch
                .get(index)
                .and_then(|frame| frame.frequency_hz)
                .map(|hz| 12.0 * hz.log2()),
            time_ms: (index * 40) as u32,
        });
    }
    Ok(frames)
}

fn distance(left: &Frame, right: &Frame) -> f32 {
    (1.0 - left
        .spectrum
        .iter()
        .zip(right.spectrum)
        .map(|(a, b)| a * b)
        .sum::<f32>())
    .clamp(0.0, 2.0)
}

fn median(values: impl Iterator<Item = f32>) -> Option<f32> {
    let mut values: Vec<_> = values.collect();
    if values.len() < 3 {
        return None;
    }
    values.sort_by(f32::total_cmp);
    Some(values[values.len() / 2])
}

pub fn assess(request: AssessmentRequest) -> Result<AssessmentResult, SpeechError> {
    if !request.is_valid() {
        return Err(SpeechError::Invalid("invalid pronunciation request"));
    }
    let learner_pcm = decode_for_stt(&request.learner_wav, InputFormat::Wav)?;
    let learner = match features(&learner_pcm) {
        Ok(value) => value,
        Err(reason) => return Ok(AssessmentResult::Unavailable(reason)),
    };
    let mut references = Vec::new();
    let mut ranges = Vec::new();
    for reference in &request.references {
        let pcm = decode_for_stt(&reference.wav, InputFormat::Wav)?;
        let frames = match features(&pcm) {
            Ok(value) => value,
            Err(_) => return Ok(AssessmentResult::Unavailable(UnavailableReason::Reference)),
        };
        let start = references.len();
        references.extend(frames);
        ranges.push(start..references.len());
    }
    let n = learner.len();
    let m = references.len();
    let ratio = n as f32 / m as f32;
    if !(0.35..=2.8).contains(&ratio) {
        return Ok(AssessmentResult::Unavailable(UnavailableReason::Alignment));
    }
    let width = m + 1;
    let mut cost = vec![f32::INFINITY; (n + 1) * width];
    let mut direction = vec![0_u8; cost.len()];
    cost[0] = 0.0;
    for i in 1..=n {
        for j in 1..=m {
            if ((i as f32 / n as f32) - (j as f32 / m as f32)).abs() > 0.3 {
                continue;
            }
            let choices = [
                cost[(i - 1) * width + j - 1],
                cost[(i - 1) * width + j] + 0.08,
                cost[i * width + j - 1] + 0.08,
            ];
            let choice = (0..3)
                .min_by(|&a, &b| choices[a].total_cmp(&choices[b]))
                .unwrap();
            cost[i * width + j] = choices[choice] + distance(&learner[i - 1], &references[j - 1]);
            direction[i * width + j] = choice as u8;
        }
    }
    if !cost[n * width + m].is_finite() {
        return Ok(AssessmentResult::Unavailable(UnavailableReason::Alignment));
    }
    let mut paths = vec![Vec::new(); ranges.len()];
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        let unit = ranges
            .iter()
            .position(|range| range.contains(&(j - 1)))
            .unwrap();
        paths[unit].push((i - 1, j - 1));
        match direction[i * width + j] {
            0 => {
                i -= 1;
                j -= 1;
            }
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    if i != 0 || j != 0 {
        return Ok(AssessmentResult::Unavailable(UnavailableReason::Alignment));
    }
    let mut result = Vec::new();
    for (unit, path) in paths.iter().enumerate() {
        let start = path.iter().map(|&(i, _)| i).min().unwrap();
        let end = path.iter().map(|&(i, _)| i).max().unwrap();
        let span = &learner[start..=end];
        let reference_span = &references[ranges[unit].clone()];
        let duration_ratio = span.len() as f32 / reference_span.len() as f32;
        let spectral_distance = path
            .iter()
            .map(|&(i, j)| distance(&learner[i], &references[j]))
            .sum::<f32>()
            / path.len() as f32;
        if span.len() < 3 || !(0.25..=4.0).contains(&duration_ratio) || spectral_distance > 0.65 {
            return Ok(AssessmentResult::Unavailable(UnavailableReason::Alignment));
        }
        let learner_baseline = median(span.iter().filter_map(|frame| frame.pitch));
        let reference_baseline = median(reference_span.iter().filter_map(|frame| frame.pitch));
        let voiced_fraction =
            span.iter().filter(|frame| frame.pitch.is_some()).count() as f32 / span.len() as f32;
        let pitch_difference_semitones =
            learner_baseline.zip(reference_baseline).and_then(|(a, b)| {
                let differences: Vec<_> = path
                    .iter()
                    .filter_map(|&(i, j)| {
                        learner[i]
                            .pitch
                            .zip(references[j].pitch)
                            .map(|(left, right)| ((left - a) - (right - b)).abs())
                    })
                    .collect();
                let unique_pairs = path
                    .iter()
                    .filter(|&&(i, j)| learner[i].pitch.is_some() && references[j].pitch.is_some())
                    .map(|&(i, _)| i)
                    .collect::<BTreeSet<_>>()
                    .len();
                (unique_pairs >= 3 && voiced_fraction >= 0.4)
                    .then(|| differences.iter().sum::<f32>() / differences.len() as f32)
            });
        result.push(SyllableComparison {
            reading: request.references[unit].reading.clone(),
            start_ms: learner[start].time_ms,
            end_ms: (learner[end].time_ms + 40).min((learner_pcm.len() / 16) as u32),
            spectral_distance,
            pitch_difference_semitones,
            voiced_fraction,
            duration_ratio,
        });
    }
    Ok(AssessmentResult::Compared(result))
}
