use zipeek_core::Word;
use zipeek_exercises::listening_choice::{ListeningQuestion, ListeningWord, prepare};

use zipeek_services::practice::PracticeRepository;
use zipeek_services::speech::{PreparedPronunciation, SpeechService};
use zipeek_application::practice::session::PracticeSession;
use zipeek_exercises::listening_choice::ListeningChoiceOptions;

use crate::practice::session_ui::preparation::PreparationError;
use zipeek_services::practice::VocabularySelection;

#[derive(Clone, PartialEq)]
pub struct ListeningRequest {
    selection: VocabularySelection,
    seed: u64,
    options: ListeningChoiceOptions,
}

#[derive(Clone, PartialEq)]
pub struct PreparedListening {
    pub question: ListeningQuestion,
    words: Vec<Word>,
    pub options: ListeningChoiceOptions,
    pub pronunciation: PreparedPronunciation,
}

impl PreparedListening {
    pub fn word(&self, id: i32) -> Option<&Word> {
        self.words.iter().find(|word| word.id.as_i32() == id)
    }
}

impl ListeningRequest {
    pub fn from_session(
        saved: &PracticeSession,
        options: ListeningChoiceOptions,
    ) -> Result<Self, PreparationError> {
        let seed = saved
            .current_step()
            .ok_or(PreparationError::Configuration)?
            .instance_seed;
        Ok(Self {
            selection: VocabularySelection::from_session(saved)?,
            seed,
            options,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
        speech: &SpeechService,
    ) -> Result<PreparedListening, PreparationError> {
        let words = self.selection.load(repository, false).await?;
        let candidates = words
            .iter()
            .map(|word| ListeningWord {
                id: word.id.as_i32(),
                hanzi: word.simplified.clone(),
            })
            .collect::<Vec<_>>();
        let question = prepare(&candidates, self.seed).map_err(PreparationError::Listening)?;
        let words = words
            .into_iter()
            .filter(|word| {
                question
                    .choices
                    .iter()
                    .any(|choice| choice.id == word.id.as_i32())
            })
            .collect::<Vec<_>>();
        let reading = words
            .iter()
            .find(|word| word.id.as_i32() == question.correct_id)
            .map(|word| word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin));
        let pronunciation = speech
            .prepare_mandarin(&question.spoken_hanzi, reading)
            .await?;
        Ok(PreparedListening {
            question,
            words,
            options: self.options,
            pronunciation,
        })
    }
}
