use serde_json::to_string;

use crate::practice::{ExerciseConfiguration, GeneratedInstance, GenerationFailure, ImageSource};

use super::{ExerciseReadiness, PracticeSession, PracticeStep, SessionStateError};

impl PracticeSession {
    pub fn recover_interrupted_generation(&mut self) -> bool {
        let mut changed = false;
        for step in self.steps.iter_mut().skip(self.current) {
            if matches!(&step.readiness, ExerciseReadiness::Generating) {
                step.readiness = ExerciseReadiness::Queued;
                changed = true;
            }
        }
        if changed {
            self.revision += 1;
        }
        changed
    }

    pub fn queue_generation(&mut self, lookahead: usize) {
        let mut prepared_or_queued = 0;
        for step in self.steps.iter_mut().skip(self.current) {
            if step.outcome.is_some() {
                continue;
            }
            match &step.readiness {
                ExerciseReadiness::Ready
                | ExerciseReadiness::Queued
                | ExerciseReadiness::Generating => prepared_or_queued += 1,
                ExerciseReadiness::NeedsGeneration if prepared_or_queued < lookahead => {
                    step.readiness = ExerciseReadiness::Queued;
                    prepared_or_queued += 1;
                }
                _ => {}
            }
        }
    }

    pub fn pending_generation(&self) -> impl Iterator<Item = &PracticeStep> {
        self.steps.iter().skip(self.current).filter(|step| {
            step.outcome.is_none() && matches!(&step.readiness, ExerciseReadiness::Queued)
        })
    }

    fn pending_step_index(&self, step_id: &str) -> Result<usize, SessionStateError> {
        if self.is_completed() || self.completed_at.is_some() {
            return Err(SessionStateError::AlreadyFinished);
        }
        let index = self
            .steps
            .iter()
            .position(|step| step.id == step_id)
            .ok_or(SessionStateError::WrongSession)?;
        if index < self.current {
            return Err(SessionStateError::AlreadyFinished);
        }
        Ok(index)
    }

    pub fn start_generation(&mut self, step_id: &str) -> Result<u32, SessionStateError> {
        let index = self.pending_step_index(step_id)?;
        let step = &mut self.steps[index];
        if step.outcome.is_some() || !matches!(&step.readiness, ExerciseReadiness::Queued) {
            return Err(SessionStateError::NotReady);
        }
        let attempt = step
            .generation_attempt
            .checked_add(1)
            .ok_or(SessionStateError::InvalidStoredSession)?;
        step.generation_attempt = attempt;
        step.readiness = ExerciseReadiness::Generating;
        self.revision += 1;
        Ok(attempt)
    }

    pub fn generation_succeeded(
        &mut self,
        step_id: &str,
        attempt: u32,
        instance: String,
    ) -> Result<(), SessionStateError> {
        let index = self.pending_step_index(step_id)?;
        let step = &mut self.steps[index];
        if step.generation_attempt != attempt {
            return Err(SessionStateError::StaleGeneration);
        }
        if !matches!(&step.readiness, ExerciseReadiness::Generating) {
            return Err(SessionStateError::NotReady);
        }
        let generated = GeneratedInstance::decode(&instance, &step.exercise_id)
            .map_err(|_| SessionStateError::InvalidResult)?;
        let instance = if let GeneratedInstance::ImageVocabulary { image, .. } = &generated {
            if matches!(image, ImageSource::ExpiredPreview) {
                return Err(SessionStateError::InvalidResult);
            }
            to_string(&generated).map_err(|_| SessionStateError::InvalidResult)?
        } else {
            instance
        };
        if let GeneratedInstance::PhraseBuilder { content } = &generated {
            match self.exercise_configurations.get(&step.configuration_id) {
                Some(ExerciseConfiguration::PhraseBuilder(options))
                    if *options == content.options => {}
                _ => return Err(SessionStateError::InvalidResult),
            }
        }
        if let GeneratedInstance::SentenceTransformation { content } = generated {
            match self.exercise_configurations.get(&step.configuration_id) {
                Some(ExerciseConfiguration::SentenceTransformation(_options)) => self
                    .material
                    .transformation_for(&step.configuration_id)
                    .pick(step.instance_seed)
                    .ok_or_else(|| "Invalid grammar selection".to_owned())
                    .and_then(|entry| content.validate_target(entry.label))
                    .map_err(|_| SessionStateError::InvalidResult)?,
                _ => return Err(SessionStateError::InvalidResult),
            }
        }
        step.generated_instance = Some(instance);
        step.readiness = ExerciseReadiness::Ready;
        self.revision += 1;
        Ok(())
    }

    pub fn generation_failed(
        &mut self,
        step_id: &str,
        attempt: u32,
        error: impl Into<GenerationFailure>,
    ) -> Result<(), SessionStateError> {
        let index = self.pending_step_index(step_id)?;
        let step = &mut self.steps[index];
        if step.generation_attempt != attempt {
            return Err(SessionStateError::StaleGeneration);
        }
        if !matches!(&step.readiness, ExerciseReadiness::Generating) {
            return Err(SessionStateError::NotReady);
        }
        let mut failure = error.into();
        if failure.message.trim().is_empty() {
            failure.message = "Preparation failed without a diagnostic".to_owned();
        }
        if !failure.valid() {
            return Err(SessionStateError::InvalidResult);
        }
        step.readiness = ExerciseReadiness::Failed(failure);
        self.revision += 1;
        Ok(())
    }

    pub fn regenerate_image(&mut self, step_id: &str) -> Result<(), SessionStateError> {
        let index = self.pending_step_index(step_id)?;
        let step = &mut self.steps[index];
        if step.exercise_id != "image-vocabulary"
            || step.outcome.is_some()
            || !matches!(&step.readiness, ExerciseReadiness::Ready)
        {
            return Err(SessionStateError::NotReady);
        }
        step.generated_instance = None;
        step.generation_attempt = 0;
        step.readiness = ExerciseReadiness::Queued;
        self.revision += 1;
        Ok(())
    }

    pub fn retry_generation(&mut self, step_id: &str) -> Result<(), SessionStateError> {
        let index = self.pending_step_index(step_id)?;
        let step = &mut self.steps[index];
        if !matches!(&step.readiness, ExerciseReadiness::Failed(_)) {
            return Err(SessionStateError::NotReady);
        }
        step.readiness = ExerciseReadiness::Queued;
        step.generated_instance = None;
        self.revision += 1;
        Ok(())
    }
}
