use super::recall_review::{RecallReviewError, RecallReviewSource, use_recall_review_source};
use crate::courses::{MaterialRepository, use_material_repository};
use crate::practice::{PracticeRepository, use_practice_repository};
use crate::settings::{PreferencesService, use_preferences_service};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
use zipeek_ai_protocol::saved_sentence_exercises::prepare_translation;
use zipeek_core::WordId;
use zipeek_exercises::translation::TranslationDirection as ExerciseTranslationDirection;

use crate::platform::service_hooks::use_database_service;
use crate::shared::randomness::random_seed;
use crate::speech::{SpeechError, SpeechService, use_speech_service};
use thiserror::Error;
use zipeek_core::practice::ExerciseVariant;
use zipeek_db::sentence_bank::{SentenceBankQuery, SentenceBankResponse};
use zipeek_exercises::definition::needs_generated_content;
use zipeek_exercises::material::{MaterialPlan, SentenceSource};
use zipeek_exercises::practice_draft::{
    MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection, VocabularySource,
};
use zipeek_services::database::DatabaseService;

use super::session_hooks::use_practice_session_store;
use crate::platform::ai::{AiRuntime, use_ai_runtime};
use crate::word_sets::{self, UserWordSet};
use yew::prelude::*;

use super::filter_source::encode;
use super::options::PracticeExerciseOptions;
use super::session_store::{
    ExerciseConfiguration, PracticeSession, PracticeSessionError, PracticeSessionStore,
    SentenceSnapshot, SessionMode,
};

fn personal_set_ids<'a>(
    sets: &'a Result<Vec<UserWordSet>, String>,
    reference: &str,
) -> Result<&'a [i32], SessionLaunchError> {
    let snapshot = sets
        .as_ref()
        .map_err(|error| SessionLaunchError::WordSetsUnavailable(error.clone()))?;
    word_sets::practice_snapshot(snapshot, reference)
        .map_err(SessionLaunchError::InvalidWordSet)?
        .ok_or(SessionLaunchError::MissingWordSet)
}

#[derive(Clone)]
pub struct SessionController {
    ai: AiRuntime,
    speech: SpeechService,
    store: PracticeSessionStore,
    recall_review: RecallReviewSource,
    database: DatabaseService,
    preferences: PreferencesService,
    materials: MaterialRepository,
    practice: PracticeRepository,
}

pub struct SessionLaunchRequest<'a> {
    pub draft: &'a PracticeDraft,
    pub sets: &'a Result<Vec<UserWordSet>, String>,
    pub exercise_options: PracticeExerciseOptions,
    pub debug_load_ms: u32,
    pub matching_mistake_tolerance: u8,
    pub needs_tts: bool,
}

#[derive(Debug, Error)]
pub enum SessionLaunchError {
    #[error("Recognition policy unavailable: {0}")]
    RecognitionPolicy(String),
    #[error("Acquired vocabulary unavailable: {0}")]
    AcquiredVocabulary(String),
    #[error("Choose valid exercise settings")]
    InvalidExerciseSettings,
    #[error("Select supported exercises and a valid Practice session mode")]
    UnsupportedSession,
    #[error("Configure an AI model in Settings before starting generated exercises")]
    MissingAiModel,
    #[error("Local sessions require 1 to 20 exercises")]
    InvalidLength,
    #[error("Word Sets unavailable: {0}")]
    WordSetsUnavailable(String),
    #[error("{0}")]
    InvalidWordSet(String),
    #[error(transparent)]
    RecallReview(#[from] RecallReviewError),
    #[error("Sentence material unavailable: {0}")]
    SentenceMaterial(String),
    #[error("Choose a saved Word Set")]
    MissingWordSet,
    #[error("Choose a valid Picture Vocabulary grid and answer count")]
    InvalidImageVocabulary,
    #[error("Select an available Sentence Transformation pattern")]
    InvalidTransformation,
    #[error("{0}")]
    InvalidNarrative(String),
    #[error("Speech preflight failed: {0}")]
    SpeechPreflight(#[source] SpeechError),
    #[error("Cannot prepare local session: {0:?}")]
    Preparation(#[source] PracticeSessionError),
    #[error("Cannot prepare exercise formats: {0:?}")]
    QuizFormats(#[source] PracticeSessionError),
    #[error("{0}")]
    Randomness(String),
    #[error("Invalid prepared session: {0:?}")]
    InvalidSession(#[source] PracticeSessionError),
    #[error("Cannot save local session: {0:?}")]
    Persistence(#[source] PracticeSessionError),
}

impl SessionController {
    fn new(
        ai: AiRuntime,
        store: PracticeSessionStore,
        speech: SpeechService,
        recall_review: RecallReviewSource,
        database: DatabaseService,
        preferences: PreferencesService,
        materials: MaterialRepository,
        practice: PracticeRepository,
    ) -> Self {
        Self {
            ai,
            store,
            speech,
            recall_review,
            database,
            preferences,
            materials,
            practice,
        }
    }

    pub async fn launch(
        &self,
        request: SessionLaunchRequest<'_>,
    ) -> Result<String, SessionLaunchError> {
        if request.needs_tts {
            self.speech
                .require_waveform()
                .await
                .map_err(SessionLaunchError::SpeechPreflight)?;
        }
        self.validate_request(&request)?;
        let review_ids = if request.draft.requires_vocabulary()
            && matches!(request.draft.vocabulary, VocabularySource::RecallReview)
        {
            Some(self.recall_review.snapshot().await?)
        } else {
            None
        };
        let acquired_ids = if let VocabularySource::AcquiredSet(id) = &request.draft.vocabulary {
            if !request.draft.supports_recall_review() {
                return Err(SessionLaunchError::AcquiredVocabulary(
                    "Choose local Matching or Multiple Choice for acquired vocabulary".into(),
                ));
            }
            let ids = self
                .materials
                .acquired_vocabulary_ids(&self.database, id)
                .await
                .map_err(|error| SessionLaunchError::AcquiredVocabulary(error.to_string()))?;
            let identities = ids
                .into_iter()
                .map(|id| WordId::try_from(i64::from(id)))
                .collect::<Result<BTreeSet<_>, _>>()
                .map_err(|error| SessionLaunchError::AcquiredVocabulary(error.to_string()))?;
            let eligible = self
                .practice
                .practice_eligible_words_by_ids(&identities)
                .await
                .map_err(|error| SessionLaunchError::AcquiredVocabulary(error.to_string()))?;
            let ids = eligible
                .into_iter()
                .filter(|word| !word.simplified.trim().is_empty() && !word.pinyin.trim().is_empty())
                .map(|word| word.id.as_i32())
                .collect::<Vec<_>>();
            if ids.len() < word_sets::MIN_PRACTICE_WORDS {
                return Err(SessionLaunchError::AcquiredVocabulary(
                    "Not enough words in the collection".into(),
                ));
            }
            Some(ids)
        } else {
            None
        };
        let sentences = self.resolve_sentences(request.draft).await?;
        let mut session = self.prepare(
            request,
            review_ids.as_deref(),
            acquired_ids.as_deref(),
            sentences,
        )?;
        self.apply_learning_preferences(&mut session)?;
        session
            .validate()
            .map_err(SessionLaunchError::InvalidSession)?;
        self.store
            .create(&session)
            .await
            .map_err(SessionLaunchError::Persistence)?;
        Ok(session.id)
    }

    async fn resolve_sentences(
        &self,
        draft: &PracticeDraft,
    ) -> Result<Option<SentenceSnapshot>, SessionLaunchError> {
        if !draft.uses_saved_sentences() {
            return Ok(None);
        }
        let set_id = match &draft.sentence_source {
            SentenceSource::PersonalSet(id) => Some(id.to_string()),
            SentenceSource::AllSaved => None,
            SentenceSource::GeneratedFromVocabulary => return Ok(None),
        };
        let response = self
            .database
            .sentence_bank_query(SentenceBankQuery::PracticeSentences { set_id })
            .await
            .map_err(|error| SessionLaunchError::SentenceMaterial(error.to_string()))?;
        let SentenceBankResponse::Sentences(records) = response else {
            return Err(SessionLaunchError::SentenceMaterial(
                "Unexpected database response".to_owned(),
            ));
        };
        let snapshot =
            SentenceSnapshot::new(records).map_err(SessionLaunchError::SentenceMaterial)?;
        if draft.has_exercise("sentence-translation") {
            let directions = match draft.translation.direction {
                TranslationDirection::ChineseToEnglish => {
                    &[ExerciseTranslationDirection::ChineseToEnglish][..]
                }
                TranslationDirection::EnglishToChinese => {
                    &[ExerciseTranslationDirection::EnglishToChinese][..]
                }
                TranslationDirection::Mixed => &[
                    ExerciseTranslationDirection::ChineseToEnglish,
                    ExerciseTranslationDirection::EnglishToChinese,
                ][..],
            };
            for direction in directions {
                let eligible = snapshot.records().iter().any(|record| {
                    record.material().is_ok_and(|material| {
                        prepare_translation(material.content(), *direction).is_ok()
                    })
                });
                if !eligible {
                    return Err(SessionLaunchError::SentenceMaterial(
                        "No saved sentence fits the selected translation direction and word-bank limits".to_owned(),
                    ));
                }
            }
        }
        Ok(Some(snapshot))
    }

    pub async fn replay(&self, saved: &PracticeSession) -> Result<String, SessionLaunchError> {
        saved
            .validate()
            .map_err(SessionLaunchError::InvalidSession)?;
        if !saved.is_completed() {
            return Err(SessionLaunchError::UnsupportedSession);
        }
        let matching = match saved.exercise_configurations.get("matching") {
            Some(ExerciseConfiguration::Matching(options)) => Some(options),
            _ => None,
        };
        if self.ai.configuration().model.trim().is_empty() {
            if saved
                .exercise_configurations
                .keys()
                .any(|id| needs_generated_content(id))
            {
                return Err(SessionLaunchError::MissingAiModel);
            }
        }
        if matching.is_some_and(|options| {
            options.formats.iter().any(|format| {
                matches!(
                    ExerciseVariant::from_seed_token(format),
                    Some(
                        ExerciseVariant::MatchingAudioHanzi | ExerciseVariant::MatchingAudioMeaning
                    )
                )
            })
        }) {
            self.speech
                .require_waveform()
                .await
                .map_err(SessionLaunchError::SpeechPreflight)?;
        }
        let seed = random_seed().map_err(SessionLaunchError::Randomness)?;
        let mut session = saved
            .replay(Uuid::now_v7().to_string(), seed)
            .map_err(SessionLaunchError::Preparation)?;
        self.apply_learning_preferences(&mut session)?;
        session
            .validate()
            .map_err(SessionLaunchError::InvalidSession)?;
        self.store
            .create(&session)
            .await
            .map_err(SessionLaunchError::Persistence)?;
        Ok(session.id)
    }

    fn apply_learning_preferences(
        &self,
        session: &mut PracticeSession,
    ) -> Result<(), SessionLaunchError> {
        let preferences = self
            .preferences
            .read_checked()
            .map_err(SessionLaunchError::RecognitionPolicy)?;
        if !preferences.recognition_policy.valid() {
            return Err(SessionLaunchError::RecognitionPolicy(
                "Invalid recognition policy".into(),
            ));
        }
        session.recognition_policy = preferences.recognition_policy;
        session.evidence_submission = preferences.evidence_submission;
        Ok(())
    }

    fn validate_request(
        &self,
        request: &SessionLaunchRequest<'_>,
    ) -> Result<(), SessionLaunchError> {
        let draft = request.draft;
        let exercise_options = &request.exercise_options;
        if !exercise_options.phrase_builder.valid()
            || !exercise_options.build_hanzi.valid()
            || !exercise_options.mosaic.valid()
            || !exercise_options.authored.valid()
            || !exercise_options.narrative_patterns.valid()
        {
            return Err(SessionLaunchError::InvalidExerciseSettings);
        }
        if draft.requires_vocabulary()
            && matches!(draft.vocabulary, VocabularySource::RecallReview)
            && !draft.supports_recall_review()
        {
            return Err(RecallReviewError::UnsupportedExercise.into());
        }
        if !draft.supports_local_vocabulary_session() {
            return Err(SessionLaunchError::UnsupportedSession);
        }
        let plan =
            MaterialPlan::from_draft(draft).map_err(|_| SessionLaunchError::UnsupportedSession)?;
        if draft.validate().is_err() {
            return Err(SessionLaunchError::InvalidExerciseSettings);
        }
        if plan.requires_text_ai() && self.ai.configuration().model.trim().is_empty() {
            return Err(SessionLaunchError::MissingAiModel);
        }
        Ok(())
    }

    fn prepare(
        &self,
        request: SessionLaunchRequest<'_>,
        review_ids: Option<&[i32]>,
        acquired_ids: Option<&[i32]>,
        sentences: Option<SentenceSnapshot>,
    ) -> Result<PracticeSession, SessionLaunchError> {
        let draft = request.draft;
        let endless = matches!(draft.length, SessionLength::Endless);
        let count = if endless {
            3
        } else {
            draft
                .length
                .resumable_rounds()
                .ok_or(SessionLaunchError::InvalidLength)?
        };
        let mut vocabulary = if draft.requires_vocabulary() {
            session_vocabulary_query(&draft.vocabulary, request.sets, review_ids, acquired_ids)?
        } else {
            BTreeMap::new()
        };
        if draft.has_exercise("character-hunt") {
            vocabulary.insert(
                "difficulty".to_owned(),
                draft.hunt_difficulty.key().to_owned(),
            );
        }
        let uuid = Uuid::now_v7();
        let seed = u64::from_le_bytes(uuid.as_bytes()[..8].try_into().expect("eight UUID bytes"));
        let mut session = PracticeSession::new(
            uuid.to_string(),
            &draft.exercise_ids,
            count,
            seed,
            vocabulary,
        )
        .map_err(SessionLaunchError::Preparation)?;
        session.sentences = sentences;
        Self::configure_session(&mut session, &request, endless)?;
        Ok(session)
    }

    fn configure_session(
        session: &mut PracticeSession,
        request: &SessionLaunchRequest<'_>,
        endless: bool,
    ) -> Result<(), SessionLaunchError> {
        let draft = request.draft;
        let exercise_options = request.exercise_options;
        #[cfg(not(debug_assertions))]
        let _ = request.debug_load_ms;
        for config in session.exercise_configurations.values_mut() {
            match config {
                ExerciseConfiguration::PhraseBuilder(options) => {
                    *options = exercise_options.phrase_builder;
                }
                ExerciseConfiguration::BuildHanzi(options) => {
                    *options = exercise_options.build_hanzi
                }
                ExerciseConfiguration::WordMosaics(options) => options.0 = exercise_options.mosaic,
                ExerciseConfiguration::FillBlank(options) => options.0 = exercise_options.authored,
                ExerciseConfiguration::AudioDictation(options) => {
                    options.0 = exercise_options.authored
                }
                ExerciseConfiguration::SpotMistake(options) => {
                    options.0 = exercise_options.authored
                }
                ExerciseConfiguration::Speaking(options) => options.0 = exercise_options.authored,
                _ => {}
            }
        }
        session.matching_mistake_tolerance = request.matching_mistake_tolerance.min(2);
        #[cfg(debug_assertions)]
        if let Some(ExerciseConfiguration::TestExercise(options)) =
            session.exercise_configurations.get_mut("test-exercise")
        {
            options.duration_ms = request.debug_load_ms;
        }
        if let Some(ExerciseConfiguration::TypeExercise(options)) =
            session.exercise_configurations.get_mut("type")
        {
            *options = exercise_options.type_exercise;
        }
        if let Some(ExerciseConfiguration::CharacterBuilder(options)) =
            session.exercise_configurations.get_mut("character-builder")
        {
            *options = exercise_options.character_builder;
        }
        if let Some(ExerciseConfiguration::SentenceBuilder(options)) =
            session.exercise_configurations.get_mut("sentence-builder")
        {
            *options = exercise_options.sentence_builder;
        }
        if !exercise_options.image_vocabulary.valid() {
            return Err(SessionLaunchError::InvalidImageVocabulary);
        }
        if let Some(ExerciseConfiguration::ImageVocabulary(options)) =
            session.exercise_configurations.get_mut("image-vocabulary")
        {
            *options = exercise_options.image_vocabulary;
        }
        if let Some(ExerciseConfiguration::ListeningChoice(options)) =
            session.exercise_configurations.get_mut("listening-choice")
        {
            *options = exercise_options.listening_choice;
        }
        if let Some(ExerciseConfiguration::WriteHanzi(options)) =
            session.exercise_configurations.get_mut("write-hanzi")
        {
            *options = exercise_options.write_hanzi;
        }
        if session
            .exercise_configurations
            .contains_key("sentence-transformation")
            && !exercise_options.sentence_transformation.valid()
        {
            return Err(SessionLaunchError::InvalidTransformation);
        }
        if let Some(ExerciseConfiguration::SentenceTransformation(options)) = session
            .exercise_configurations
            .get_mut("sentence-transformation")
        {
            *options = exercise_options.sentence_transformation;
        }
        exercise_options
            .narrative
            .validate()
            .map_err(|error| SessionLaunchError::InvalidNarrative(error.to_owned()))?;
        for id in [
            "story-builder",
            "reading-comprehension",
            "conversation-practice",
            "dialogue-response",
        ] {
            let configuration = session.exercise_configurations.get_mut(id);
            match configuration {
                Some(ExerciseConfiguration::StoryBuilder(options)) => {
                    options.0 = exercise_options.narrative;
                    options.1 = exercise_options.narrative_patterns;
                }
                Some(ExerciseConfiguration::ReadingComprehension(options)) => {
                    options.0 = exercise_options.narrative;
                    options.1 = exercise_options.narrative_patterns;
                }
                Some(
                    ExerciseConfiguration::ConversationPractice(options)
                    | ExerciseConfiguration::DialogueResponse(options),
                ) => {
                    options.0 = exercise_options.narrative;
                    options.1 = exercise_options.narrative_patterns;
                }
                _ => {}
            }
        }
        let direction = match draft.translation.direction {
            TranslationDirection::ChineseToEnglish => "zh-to-en",
            TranslationDirection::EnglishToChinese => "en-to-zh",
            TranslationDirection::Mixed => "mixed",
        }
        .to_owned();
        if let Some(ExerciseConfiguration::SentenceTranslation(options)) = session
            .exercise_configurations
            .get_mut("sentence-translation")
        {
            options.direction = direction;
            options.show_pinyin = exercise_options.translation_show_pinyin;
            options.show_slots = exercise_options.translation_show_slots;
            options.highlight_boundary_words =
                exercise_options.translation_highlight_boundary_words;
            options.play_source_audio = exercise_options.translation_play_source_audio;
        }
        session.session_mode = if endless {
            SessionMode::Endless
        } else {
            SessionMode::Fixed
        };
        session
            .configure_quiz_formats(
                &draft.matching_formats,
                &draft.multiple_choice_formats,
                draft.matching_column_order == MatchingColumnOrder::Reversed,
            )
            .map_err(SessionLaunchError::QuizFormats)?;
        if let Some(ExerciseConfiguration::Matching(options)) =
            session.exercise_configurations.get_mut("matching")
        {
            options.pair_count = exercise_options.matching_pairs;
            options.show_pinyin = exercise_options.matching_show_pinyin;
            options.play_hanzi_audio = exercise_options.matching_play_hanzi_audio;
        }
        session
            .initialize_schedule()
            .map_err(SessionLaunchError::InvalidSession)?;
        Ok(())
    }
}

fn session_vocabulary_query(
    source: &VocabularySource,
    sets: &Result<Vec<UserWordSet>, String>,
    review_ids: Option<&[i32]>,
    acquired_ids: Option<&[i32]>,
) -> Result<BTreeMap<String, String>, SessionLaunchError> {
    let mut query = BTreeMap::new();
    match source {
        VocabularySource::AcquiredSet(_) => {
            let ids = acquired_ids.ok_or_else(|| {
                SessionLaunchError::AcquiredVocabulary("Collection unavailable".into())
            })?;
            query.insert(
                "set_ids".into(),
                ids.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        VocabularySource::RecallReview => {
            let ids = review_ids.ok_or_else(|| RecallReviewError::Unavailable)?;
            query.insert(
                "set_ids".to_owned(),
                ids.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        VocabularySource::Dictionary(filters) => {
            query.insert("source".to_owned(), encode(filters));
        }
        VocabularySource::PersonalSet { reference } => {
            let ids = personal_set_ids(sets, reference)?;
            query.insert(
                "set_ids".to_owned(),
                ids.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
    }
    Ok(query)
}

#[hook]
pub fn use_session_controller() -> SessionController {
    let ai = use_ai_runtime();
    let store = use_practice_session_store();
    let speech = use_speech_service();
    let recall_review = use_recall_review_source();
    let database = use_database_service();
    let preferences = use_preferences_service();
    let materials = use_material_repository();
    let practice = use_practice_repository();
    SessionController::new(
        ai,
        store,
        speech,
        recall_review,
        database,
        preferences,
        materials,
        practice,
    )
}
