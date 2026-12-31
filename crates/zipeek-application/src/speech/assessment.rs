#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceDifference {
    Small,
    Noticeable,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PronunciationFeedback {
    pub sound: ReferenceDifference,
    pub pitch: ReferenceDifference,
}

impl PronunciationFeedback {
    pub fn provisional(
        spectral_distance: f32,
        pitch_difference: Option<f32>,
        voiced_fraction: f32,
    ) -> Self {
        let sound = difference(Some(spectral_distance), 0.25);
        let pitch = difference(pitch_difference.filter(|_| voiced_fraction >= 0.4), 1.5);
        Self { sound, pitch }
    }
}

fn difference(value: Option<f32>, small_limit: f32) -> ReferenceDifference {
    match value.filter(|value| value.is_finite() && *value >= 0.0) {
        Some(value) if value <= small_limit => ReferenceDifference::Small,
        Some(_) => ReferenceDifference::Noticeable,
        None => ReferenceDifference::Unavailable,
    }
}
