use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::{QuizRound, QuizWord, prepare_for_format_with_count};

use crate::practice::generated::GeneratedInstance;
use crate::practice::session_store::{ExerciseConfiguration, PracticeStep};
use crate::practice::session_ui::preparation::PreparationError;
use crate::practice::session_ui::vocabulary_exercises::VocabularySelection;
use crate::practice::{PracticeRepository, PracticeSession};

#[derive(Clone, PartialEq)]
enum QuizVocabulary {
    Dictionary(VocabularySelection),
    Generated(Vec<QuizWord>),
}

#[derive(Clone, PartialEq)]
pub struct QuizRequest {
    source: QuizVocabulary,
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
        let (pair_count, generated) = match configuration {
            ExerciseConfiguration::Matching(options) if !format.is_mcq() => {
                (usize::from(options.pair_count), options.ai_generated)
            }
            ExerciseConfiguration::MultipleChoice(_) if format.is_mcq() => (4, false),
            _ => return Err(PreparationError::Configuration),
        };
        let source = match &step.generated_instance {
            Some(raw) => match GeneratedInstance::decode(raw, "matching")? {
                GeneratedInstance::Matching { words } => QuizVocabulary::Generated(words),
                _ => return Err(PreparationError::Configuration),
            },
            None if generated => return Err(PreparationError::MissingGenerated),
            None => QuizVocabulary::Dictionary(VocabularySelection::from_session(saved)?),
        };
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
        let candidates = match &self.source {
            QuizVocabulary::Generated(words) => words.clone(),
            QuizVocabulary::Dictionary(selection) => {
                let words = selection.load(repository, false).await?;
                repository
                    .quiz_vocabulary(&words, selection.filters(), self.seed)
                    .await?
            }
        };
        prepare_for_format_with_count(&candidates, self.seed, self.format, self.pair_count)
            .map_err(PreparationError::Quiz)
    }
}
