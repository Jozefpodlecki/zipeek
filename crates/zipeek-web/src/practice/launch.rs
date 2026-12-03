use crate::platform::ai::AiRuntime;
use crate::practice::session_store::ExerciseReadiness;
use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionStore;

use crate::practice::filter_source::encode;

use zipeek_exercises::definition::needs_generated_content;

use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::session_store::SessionMode;
use crate::practice::options::PracticeExerciseOptions;
use zipeek_exercises::practice_draft::MatchingColumnOrder;
use zipeek_exercises::practice_draft::PracticeDraft;
use zipeek_exercises::practice_draft::TranslationDirection;

use std::collections::HashMap;

use zipeek_exercises::practice_draft::{SessionLength, VocabularySource};

use crate::word_sets::model as word_sets;
use crate::word_sets::model::UserWordSet;

fn personal_set_ids<'a>(
    sets: &'a Result<Vec<UserWordSet>, String>,
    reference: &str,
) -> Result<&'a [i32], String> {
    let snapshot = sets
        .as_ref()
        .map_err(|error| format!("Word Sets unavailable: {error}"))?;
    word_sets::practice_snapshot(snapshot, reference)?
        .ok_or_else(|| "Choose a saved Word Set".to_owned())
}

pub(crate) fn create_session(
    ai_client: &AiRuntime,
    draft: &PracticeDraft,
    sets: &Result<Vec<UserWordSet>, String>,
    store: &PracticeSessionStore,
    exercise_options: PracticeExerciseOptions,
    debug_load_ms: u32,
    matching_mistake_tolerance: u8,
) -> Result<String, String> {
    #[cfg(not(debug_assertions))]
    let _ = debug_load_ms;
    if !exercise_options.build_hanzi.valid() || !exercise_options.mosaic.valid() || !exercise_options.authored.valid() || !exercise_options.narrative_patterns.valid() {
        return Err("Choose valid exercise settings".to_owned());
    }
    if !draft.supports_local_vocabulary_session() {
        return Err("Select supported exercises and a valid Practice session mode".to_owned());
    }
    if draft
        .exercise_ids
        .iter()
        .any(|id| needs_generated_content(id))
        && ai_client.configuration().model.trim().is_empty()
    {
        return Err(
            "Configure an AI model in Settings before starting generated exercises".to_owned(),
        );
    }
    if draft.has_exercise("matching")
        && exercise_options.matching_ai_generated
        && ai_client.configuration().model.trim().is_empty()
    {
        return Err(
            "Configure an AI model in Settings before generating Matching questions".to_owned(),
        );
    }
    let endless = matches!(draft.length, SessionLength::Endless);
    let count = if endless {
        3
    } else {
        draft
            .length
            .resumable_rounds()
            .ok_or_else(|| "Local sessions require 1 to 20 exercises".to_owned())?
    };
    let mut vocabulary = session_vocabulary_query(&draft.vocabulary, sets)?;
    if draft.has_exercise("character-hunt") {
        vocabulary.insert(
            "difficulty".to_owned(),
            draft.hunt_difficulty.key().to_owned(),
        );
    }
    let uuid = uuid::Uuid::now_v7();
    let session_id = uuid.to_string();
    let seed = u64::from_le_bytes(uuid.as_bytes()[..8].try_into().expect("eight UUID bytes"));
    let mut session = PracticeSession::new(
        session_id.clone(),
        &draft.exercise_ids,
        count,
        seed,
        vocabulary.into_iter().collect(),
    )
    .map_err(|error| format!("Cannot prepare local session: {error:?}"))?;
    for config in session.exercise_configurations.values_mut() {
        match config {
            ExerciseConfiguration::BuildHanzi(options) => *options = exercise_options.build_hanzi,
            ExerciseConfiguration::WordMosaics(options) => options.0 = exercise_options.mosaic,
            ExerciseConfiguration::FillBlank(options) => options.0 = exercise_options.authored,
            ExerciseConfiguration::AudioDictation(options) => options.0 = exercise_options.authored,
            ExerciseConfiguration::SpotMistake(options) => options.0 = exercise_options.authored,
            ExerciseConfiguration::Speaking(options) => options.0 = exercise_options.authored,
            _ => {}
        }
    }
    session.matching_mistake_tolerance = matching_mistake_tolerance.min(2);
    #[cfg(debug_assertions)]
    if let Some(ExerciseConfiguration::TestExercise(options)) =
        session.exercise_configurations.get_mut("test-exercise")
    {
        options.duration_ms = debug_load_ms;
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
        return Err("Choose a valid Picture Vocabulary grid and answer count".to_owned());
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
        return Err("Select an available Sentence Transformation pattern".to_owned());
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
        .map_err(str::to_owned)?;
    for id in ["story-builder", "reading-comprehension", "conversation-practice"] {
        let configuration = session.exercise_configurations.get_mut(id);
        match configuration {
            Some(ExerciseConfiguration::StoryBuilder(options)) => { options.0 = exercise_options.narrative; options.1 = exercise_options.narrative_patterns; },
            Some(ExerciseConfiguration::ReadingComprehension(options)) => { options.0 = exercise_options.narrative; options.1 = exercise_options.narrative_patterns; },
            Some(ExerciseConfiguration::ConversationPractice(options)) => { options.0 = exercise_options.narrative; options.1 = exercise_options.narrative_patterns; },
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
        options.highlight_boundary_words = exercise_options.translation_highlight_boundary_words;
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
        .map_err(|error| format!("Cannot prepare exercise formats: {error:?}"))?;
    if let Some(ExerciseConfiguration::Matching(options)) = session.exercise_configurations.get_mut("matching") {
        options.pair_count = exercise_options.matching_pairs;
        options.ai_generated = exercise_options.matching_ai_generated;
        options.show_pinyin = exercise_options.matching_show_pinyin;
        options.play_hanzi_audio = exercise_options.matching_play_hanzi_audio;
    }
    if exercise_options.matching_ai_generated {
        for step in &mut session.steps {
            if step.exercise_id == "matching" {
                step.readiness = ExerciseReadiness::NeedsGeneration;
            }
        }
        session.queue_generation(2);
    }
    session
        .replenish_endless_steps()
        .map_err(|error| format!("Cannot prepare upcoming exercises: {error:?}"))?;
    session.queue_generation(3);
    session
        .validate()
        .map_err(|error| format!("Invalid prepared session: {error:?}"))?;
    store
        .create(&session)
        .map_err(|error| format!("Cannot save local session: {error:?}"))?;
    Ok(session_id)
}

pub(crate) fn session_vocabulary_query(
    source: &VocabularySource,
    sets: &Result<Vec<UserWordSet>, String>,
) -> Result<HashMap<String, String>, String> {
    let mut query = HashMap::new();
    match source {
        VocabularySource::Dictionary(filters) => {
            query.insert(
                "source".to_owned(),
                encode(filters),
            );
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
