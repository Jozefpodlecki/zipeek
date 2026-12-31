use serde::{Deserialize, Serialize};

pub const ASSESSMENT_PATH: &str = "/v1/pronunciation-assessment";
pub const ASSESSMENT_CONTENT_TYPE: &str = "application/octet-stream";
pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_RESULT_BYTES: usize = 16_384;
pub const MAX_SYLLABLES: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReferenceSyllable {
    pub reading: String,
    pub wav: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssessmentRequest {
    pub learner_wav: Vec<u8>,
    pub references: Vec<ReferenceSyllable>,
}

impl AssessmentRequest {
    pub fn is_valid(&self) -> bool {
        (44..=960_044).contains(&self.learner_wav.len())
            && (1..=MAX_SYLLABLES).contains(&self.references.len())
            && self.references.iter().all(|reference| {
                (44..=192_044).contains(&reference.wav.len()) && valid_reading(&reference.reading)
            })
            && self
                .references
                .iter()
                .map(|reference| reference.wav.len())
                .sum::<usize>()
                <= 960_352
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_REQUEST_BYTES {
            return None;
        }
        let (value, remaining) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        (remaining.is_empty() && value.is_valid()).then_some(value)
    }
}

fn valid_reading(reading: &str) -> bool {
    let bytes = reading.as_bytes();
    (2..=12).contains(&bytes.len())
        && bytes[..bytes.len() - 1].iter().all(u8::is_ascii_lowercase)
        && matches!(bytes.last(), Some(b'1'..=b'5'))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SyllableComparison {
    pub reading: String,
    pub start_ms: u32,
    pub end_ms: u32,
    pub spectral_distance: f32,
    pub pitch_difference_semitones: Option<f32>,
    pub voiced_fraction: f32,
    pub duration_ratio: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnavailableReason {
    TooQuiet,
    Clipped,
    TooShort,
    Alignment,
    Reference,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AssessmentResult {
    Compared(Vec<SyllableComparison>),
    Unavailable(UnavailableReason),
}

impl AssessmentResult {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_RESULT_BYTES {
            return None;
        }
        let (value, remaining) = postcard::take_from_bytes::<Self>(bytes).ok()?;
        let valid = match &value {
            Self::Unavailable(_) => true,
            Self::Compared(syllables) => {
                (1..=MAX_SYLLABLES).contains(&syllables.len())
                    && syllables.iter().all(|syllable| {
                        valid_reading(&syllable.reading)
                            && syllable.start_ms < syllable.end_ms
                            && syllable.end_ms <= 30_000
                            && syllable.spectral_distance.is_finite()
                            && (0.0..=2.0).contains(&syllable.spectral_distance)
                            && syllable.voiced_fraction.is_finite()
                            && (0.0..=1.0).contains(&syllable.voiced_fraction)
                            && syllable.duration_ratio.is_finite()
                            && (0.0..=20.0).contains(&syllable.duration_ratio)
                            && syllable.pitch_difference_semitones.is_none_or(|value| {
                                value.is_finite() && (0.0..=80.0).contains(&value)
                            })
                    })
                    && syllables
                        .windows(2)
                        .all(|pair| pair[0].start_ms <= pair[1].start_ms)
            }
        };
        (remaining.is_empty() && valid).then_some(value)
    }
}
