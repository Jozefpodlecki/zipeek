use std::rc::Rc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaveformPeaks(Rc<[f32]>);

impl WaveformPeaks {
    pub fn from_levels(levels: &[f32]) -> Self {
        Self(
            levels
                .iter()
                .map(|level| {
                    if level.is_finite() {
                        level.clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })
                .collect::<Vec<_>>()
                .into(),
        )
    }

    pub fn from_samples(samples: &[f32], columns: usize) -> Self {
        Self(waveform_peaks(samples, columns).into())
    }

    pub fn as_slice(&self) -> &[f32] {
        &self.0
    }
}

fn waveform_peaks(samples: &[f32], columns: usize) -> Vec<f32> {
    if samples.is_empty() || columns == 0 {
        return Vec::new();
    }
    let mut peaks = (0..columns)
        .map(|column| {
            let start = column * samples.len() / columns;
            let end = ((column + 1) * samples.len() / columns)
                .max(start + 1)
                .min(samples.len());
            samples[start..end]
                .iter()
                .copied()
                .filter(|value| value.is_finite())
                .map(f32::abs)
                .fold(0.0_f32, f32::max)
        })
        .collect::<Vec<_>>();
    let maximum = peaks.iter().copied().fold(0.0_f32, f32::max);
    if maximum > 0.0 {
        for peak in &mut peaks {
            *peak = (*peak / maximum).clamp(0.0, 1.0);
        }
    }
    peaks
}
