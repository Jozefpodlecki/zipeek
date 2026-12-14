use super::{ExerciseReadiness, PracticeSession, PracticeSessionId, SessionStateError};
use crate::practice::{ExerciseConfiguration, GenerationError};
use zipeek_exercises::{
    ai_narrative::NarrativeSettings, image_questions::ImageVocabularyOptions,
    phrase_builder::PhraseOptions,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerationIdentity {
    session: PracticeSessionId,
    step: String,
    attempt: u32,
}

impl GenerationIdentity {
    pub fn step_id(&self) -> &str {
        &self.step
    }

    pub fn accepts(&self, session: &PracticeSession) -> bool {
        session.id == self.session
            && !session.is_completed()
            && session.completed_at.is_none()
            && session.steps.iter().skip(session.current).any(|step| {
                step.id == self.step
                    && step.generation_attempt == self.attempt
                    && step.outcome.is_none()
                    && step.readiness == ExerciseReadiness::Generating
            })
    }

    pub fn reconcile(
        &self,
        session: &mut PracticeSession,
        generated: Result<String, GenerationError>,
    ) -> Result<bool, SessionStateError> {
        if !self.accepts(session) {
            return Ok(false);
        }
        match generated {
            Ok(instance) => session.generation_succeeded(&self.step, self.attempt, instance)?,
            Err(error) => session.generation_failed(&self.step, self.attempt, error.into_failure())?,
        }
        session.start_current()?;
        Ok(true)
    }
}

pub struct SessionGenerationRequest {
    pub started: PracticeSession,
    pub identity: GenerationIdentity,
    pub exercise_id: String,
    pub configuration_id: String,
    pub seed: u64,
    pub translation_ordinal: usize,
    pub narrative: NarrativeSettings,
    pub image_options: ImageVocabularyOptions,
    pub phrase_options: PhraseOptions,
}

impl PracticeSession {
    pub fn admit_generation(&self) -> Result<Option<SessionGenerationRequest>, SessionStateError> {
        if self.completed_at.is_some()
            || self.is_completed()
            || self.steps.iter().any(|step| step.readiness == ExerciseReadiness::Generating)
        {
            return Ok(None);
        }
        let Some(next) = self.pending_generation().next() else {
            return Ok(None);
        };
        let mut started = self.clone();
        let attempt = started.start_generation(&next.id)?;
        let configuration = self.exercise_configurations.get(&next.configuration_id);
        let narrative = match configuration {
            Some(ExerciseConfiguration::StoryBuilder(settings)) => settings.0,
            Some(ExerciseConfiguration::ReadingComprehension(settings)) => settings.0,
            Some(ExerciseConfiguration::ConversationPractice(settings))
            | Some(ExerciseConfiguration::DialogueResponse(settings)) => settings.0,
            _ => NarrativeSettings::default(),
        };
        let image_options = match configuration {
            Some(ExerciseConfiguration::ImageVocabulary(options)) => *options,
            _ => ImageVocabularyOptions::default(),
        };
        let phrase_options = match configuration {
            Some(ExerciseConfiguration::PhraseBuilder(options)) => *options,
            _ => PhraseOptions::default(),
        };
        Ok(Some(SessionGenerationRequest {
            identity: GenerationIdentity {
                session: self.id.clone(),
                step: next.id.clone(),
                attempt,
            },
            started,
            exercise_id: next.exercise_id.clone(),
            configuration_id: next.configuration_id.clone(),
            seed: next.instance_seed,
            translation_ordinal: self.steps.iter().take_while(|step| step.id != next.id)
                .filter(|step| step.exercise_id == "sentence-translation").count(),
            narrative,
            image_options,
            phrase_options,
        }))
    }
}
