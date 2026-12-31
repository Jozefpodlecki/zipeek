use zipeek_application::{practice::session::PracticeSession, speech::PronunciationRequest};
use zipeek_core::Word;
use zipeek_exercises::{authored::AuthoredOptions, speaking::select_word};
use zipeek_services::{
    practice::{PracticeRepository, VocabularySelection},
    speech::*,
};

use crate::practice::session_ui::preparation::PreparationError;

#[derive(Clone, PartialEq)]
pub struct SpeakingRequest {
    selection: VocabularySelection,
    session_seed: u64,
    ordinal: usize,
    options: AuthoredOptions,
}

#[derive(Clone, PartialEq)]
pub struct PreparedSpeaking {
    pub word: Word,
    pub options: AuthoredOptions,
    pub target: PronunciationRequest,
    pub reference: PreparedPronunciation,
}

impl SpeakingRequest {
    pub fn from_session(
        saved: &PracticeSession,
        options: AuthoredOptions,
    ) -> Result<Self, PreparationError> {
        let step = saved
            .current_step()
            .ok_or(PreparationError::Configuration)?;
        let ordinal = saved
            .steps
            .iter()
            .take(saved.current)
            .filter(|previous| previous.exercise_id == step.exercise_id)
            .count();
        Ok(Self {
            selection: VocabularySelection::from_session(saved)?,
            session_seed: saved.scheduling_seed,
            ordinal,
            options,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
        speech: &SpeechService,
    ) -> Result<PreparedSpeaking, PreparationError> {
        let words = self.selection.load_exact(repository).await?;
        let word = select_word(words, self.session_seed, self.ordinal).ok_or(
            PreparationError::InsufficientVocabulary {
                found: 0,
                needed: 1,
            },
        )?;
        let reading = word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin);
        let target = PronunciationRequest::new(&word.simplified, "zh-CN", Some(reading))
            .ok_or(SpeechError::InvalidText)?;
        let reference = speech.prepare_assessment_reference(target.clone()).await?;
        Ok(PreparedSpeaking {
            word,
            options: self.options,
            target,
            reference,
        })
    }
}
