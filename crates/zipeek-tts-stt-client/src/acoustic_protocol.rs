use serde::{Deserialize, Serialize};

pub const ANALYSIS_PATH: &str = "/v1/acoustic-analysis";
pub const ANALYSIS_CONTENT_TYPE: &str = "application/octet-stream";
pub const MAX_ANALYSIS_BYTES: usize = 16_384;
pub const MAX_DURATION_MS: u32 = 30_000;
pub const FRAME_MS: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PitchFrame {
    pub center_ms: u32,
    pub frequency_hz: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AcousticMeasurements {
    pub duration_ms: u32,
    pub rms: f32,
    pub peak: f32,
    pub near_full_scale_fraction: f32,
    pub pitch: Vec<PitchFrame>,
}

impl AcousticMeasurements {
    pub fn is_valid(&self) -> bool {
        self.duration_ms <= MAX_DURATION_MS
            && [self.rms, self.peak, self.near_full_scale_fraction]
                .iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
            && self.rms <= self.peak + f32::EPSILON
            && self.pitch.len() == (self.duration_ms / FRAME_MS) as usize
            && self.pitch.iter().enumerate().all(|(index, frame)| {
                frame.center_ms == index as u32 * FRAME_MS + FRAME_MS / 2
                    && frame
                        .frequency_hz
                        .is_none_or(|hz| hz.is_finite() && (60.0..=500.0).contains(&hz))
            })
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_ANALYSIS_BYTES {
            return None;
        }
        let (value, remaining) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        (remaining.is_empty() && value.is_valid()).then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_frames_and_wire_boundary() {
        let mut value = AcousticMeasurements {
            duration_ms: 80,
            rms: 0.2,
            peak: 0.4,
            near_full_scale_fraction: 0.0,
            pitch: vec![
                PitchFrame {
                    center_ms: 20,
                    frequency_hz: Some(180.0),
                },
                PitchFrame {
                    center_ms: 60,
                    frequency_hz: None,
                },
            ],
        };
        let mut bytes = postcard::to_allocvec(&value).unwrap();
        assert_eq!(AcousticMeasurements::decode(&bytes), Some(value.clone()));
        bytes.push(0);
        assert!(AcousticMeasurements::decode(&bytes).is_none());
        value.pitch[0].frequency_hz = Some(f32::NAN);
        assert!(!value.is_valid());
        value.pitch[0].frequency_hz = Some(180.0);
        value.pitch[1].center_ms = 20;
        assert!(!value.is_valid());
        assert!(AcousticMeasurements::decode(&vec![0; MAX_ANALYSIS_BYTES + 1]).is_none());
    }
}
