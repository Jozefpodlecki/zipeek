use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::{QuizRound, prepare_for_format_with_count};

use crate::practice::PracticeRepository;
use crate::practice::session_ui::preparation::PreparationError;
use crate::practice::session_ui::vocabulary_exercises::VocabularySelection;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_application::practice::session::PracticeSession;
use zipeek_application::practice::session::PracticeStep;

#[derive(Clone, PartialEq)]
pub struct QuizRequest {
    source: VocabularySelection,
    seed: u64,
    format: ExerciseVariant,
    pair_count: usize,
}

impl QuizRequest {
    pub fn from_session(
        saved: &PracticeSession,
        step: &PracticeStep,
        configuration: &ExerciseConfiguration,
    ) -> Result<Self, PreparationError> {
        let format = step
            .quiz_format
            .as_deref()
            .and_then(ExerciseVariant::from_seed_token)
            .ok_or(PreparationError::QuizFormat)?;
        let pair_count = match configuration {
            ExerciseConfiguration::Matching(options) if !format.is_mcq() => {
                usize::from(options.pair_count)
            }
            ExerciseConfiguration::MultipleChoice(options) if format.is_mcq() => options
                .counts
                .for_answer(format.modalities().1)
                .choose(step.instance_seed)
                .ok_or(PreparationError::Configuration)?,
            _ => return Err(PreparationError::Configuration),
        };
        if step.generated_instance.is_some() {
            return Err(PreparationError::Configuration);
        }
        let source = VocabularySelection::from_session(saved)?;
        Ok(Self {
            source,
            seed: step.instance_seed,
            format,
            pair_count,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
    ) -> Result<QuizRound, PreparationError> {
        let words = self.source.load_for_quiz(repository).await?;
        let candidates = repository
            .quiz_vocabulary(
                &words,
                self.source.filters(),
                self.seed,
                self.format.needs_image(),
            )
            .await?;
        prepare_for_format_with_count(&candidates, self.seed, self.format, self.pair_count)
            .map_err(PreparationError::Quiz)
    }
}
