use serde::{Deserialize, Serialize};
use zipeek_ai_protocol::contextual_sentence::valid_description;
use zipeek_core::practice::ExerciseVariant;
use zipeek_core::seeded_random::SeededRandom;

use crate::preferences::IllustrationPreferences;

use super::{
    GeneratedInstance,
    session::{ExerciseReadiness, PracticeSession, PracticeStep},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextualScene {
    description: String,
}

impl ContextualScene {
    pub fn new(description: String) -> Option<Self> {
        valid_description(&description).then_some(Self { description })
    }

    pub fn valid(&self) -> bool {
        valid_description(&self.description)
    }

    pub fn prompt(&self) -> String {
        format!(
            "Illustration of this everyday scene: {}. Natural understated colors, balanced composition, clear focal subject, generous surrounding space. No text, writing, letters, captions, logos, or watermark.",
            self.description
        )
    }
}

pub fn wants_contextual_scene(preferences: IllustrationPreferences, seed: u64) -> bool {
    preferences.enabled
        && SeededRandom::new(seed ^ 0xc235_8d1a_9f60_42e7).index(100)
            < usize::from(preferences.frequency())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextualCandidate {
    pub step_id: String,
    pub generation_attempt: u32,
    pub scene: ContextualScene,
}

impl ContextualCandidate {
    pub fn for_step(step: &PracticeStep) -> Option<Self> {
        if step.exercise_id != "sentence-translation"
            || step.outcome.is_some()
            || step.readiness != ExerciseReadiness::Ready
        {
            return None;
        }
        let raw = step.generated_instance.as_deref()?;
        let GeneratedInstance::SentenceTranslation {
            contextual_scene: Some(scene),
            ..
        } = GeneratedInstance::decode(raw, &step.exercise_id).ok()?
        else {
            return None;
        };
        Some(Self {
            step_id: step.id.clone(),
            generation_attempt: step.generation_attempt,
            scene,
        })
    }
}

pub fn contextual_candidates(
    session: &PracticeSession,
    preferences: IllustrationPreferences,
) -> Vec<ContextualCandidate> {
    if !preferences.enabled
        || preferences.frequency() == 0
        || session.is_completed()
        || session.sentences.is_some()
    {
        return Vec::new();
    }
    let count = if preferences.prefetch { 2 } else { 1 };
    session
        .steps
        .iter()
        .skip(session.current)
        .take(count)
        .filter_map(ContextualCandidate::for_step)
        .collect()
}

pub fn contextual_admission(session: &PracticeSession) -> bool {
    !session
        .steps
        .iter()
        .skip(session.current)
        .take(3)
        .any(|step| {
            (step.exercise_id == "image-vocabulary"
                && matches!(
                    step.readiness,
                    ExerciseReadiness::Queued | ExerciseReadiness::Generating
                ))
                || (step.outcome.is_none()
                    && step
                        .quiz_format
                        .as_deref()
                        .and_then(ExerciseVariant::from_seed_token)
                        .is_some_and(ExerciseVariant::needs_image))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_bounds_and_repeatability() {
        let mut preferences = IllustrationPreferences {
            enabled: true,
            frequency: 0,
            prefetch: true,
        };
        assert!(!wants_contextual_scene(preferences, 42));
        preferences.frequency = 100;
        assert!(wants_contextual_scene(preferences, 42));
        preferences.enabled = false;
        assert!(!wants_contextual_scene(preferences, 42));
        preferences.enabled = true;
        preferences.frequency = 50;
        let first: Vec<_> = (0..128)
            .map(|seed| wants_contextual_scene(preferences, seed))
            .collect();
        assert!(first.contains(&true) && first.contains(&false));
        assert_eq!(
            first,
            (0..128)
                .map(|seed| wants_contextual_scene(preferences, seed))
                .collect::<Vec<_>>()
        );
    }
}
