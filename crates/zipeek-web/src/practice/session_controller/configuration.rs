use zipeek_application::practice::PracticeExerciseOptions;
use zipeek_application::practice::session::{PracticeSession};
use zipeek_application::practice::{ExerciseConfiguration, SessionMode};
use zipeek_exercises::practice_draft::{MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection};

use super::{SessionLaunchError, SessionLaunchSpec};

pub(super) fn validate_options(draft: &PracticeDraft, options: &PracticeExerciseOptions) -> Result<(), SessionLaunchError> {
    let has = |id: &str| draft.has_exercise(id);
    if (has("phrase-builder") && !options.phrase_builder.valid())
        || (has("build-hanzi") && !options.build_hanzi.valid())
        || (has("word-mosaics") && !options.mosaic.valid())
        || (["fill-blank", "audio-dictation", "spot-mistake", "speaking"].into_iter().any(has) && !options.authored.valid())
        || (has("type") && !options.type_exercise.valid())
        || (has("matching") && !(2..=7).contains(&options.matching_pairs))
    {
        return Err(SessionLaunchError::InvalidExerciseSettings);
    }
    if has("image-vocabulary") && !options.image_vocabulary.valid() {
        return Err(SessionLaunchError::InvalidImageVocabulary);
    }
    if has("sentence-transformation") && !options.sentence_transformation.valid() {
        return Err(SessionLaunchError::InvalidTransformation);
    }
    if ["story-builder", "reading-comprehension", "conversation-practice", "dialogue-response"].into_iter().any(has) {
        if !options.narrative_patterns.valid() {
            return Err(SessionLaunchError::InvalidExerciseSettings);
        }
        options.narrative.validate().map_err(|error| SessionLaunchError::InvalidNarrative(error.to_owned()))?;
    }
    Ok(())
}

pub(super) fn configure(session: &mut PracticeSession, spec: &SessionLaunchSpec) -> Result<(), SessionLaunchError> {
    let draft = spec.draft();
    let options = spec.options();
    for configuration in session.exercise_configurations.values_mut() {
        match configuration {
            ExerciseConfiguration::PhraseBuilder(value) => *value = options.phrase_builder,
            ExerciseConfiguration::BuildHanzi(value) => *value = options.build_hanzi,
            ExerciseConfiguration::WordMosaics(value) => value.0 = options.mosaic,
            ExerciseConfiguration::FillBlank(value) => value.0 = options.authored,
            ExerciseConfiguration::AudioDictation(value) => value.0 = options.authored,
            ExerciseConfiguration::SpotMistake(value) => value.0 = options.authored,
            ExerciseConfiguration::Speaking(value) => value.0 = options.authored,
            ExerciseConfiguration::TypeExercise(value) => *value = options.type_exercise,
            ExerciseConfiguration::CharacterBuilder(value) => *value = options.character_builder,
            ExerciseConfiguration::SentenceBuilder(value) => *value = options.sentence_builder,
            ExerciseConfiguration::ImageVocabulary(value) => *value = options.image_vocabulary,
            ExerciseConfiguration::ListeningChoice(value) => *value = options.listening_choice,
            ExerciseConfiguration::WriteHanzi(value) => *value = options.write_hanzi,
            ExerciseConfiguration::SentenceTransformation(value) => *value = options.sentence_transformation,
            ExerciseConfiguration::StoryBuilder(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            ExerciseConfiguration::ReadingComprehension(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            ExerciseConfiguration::ConversationPractice(value) | ExerciseConfiguration::DialogueResponse(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            ExerciseConfiguration::SentenceTranslation(value) => {
                value.direction = match draft.translation.direction {
                    TranslationDirection::ChineseToEnglish => "zh-to-en",
                    TranslationDirection::EnglishToChinese => "en-to-zh",
                    TranslationDirection::Mixed => "mixed",
                }.to_owned();
                value.show_pinyin = options.translation_show_pinyin;
                value.show_slots = options.translation_show_slots;
                value.highlight_boundary_words = options.translation_highlight_boundary_words;
                value.play_source_audio = options.translation_play_source_audio;
            }
            ExerciseConfiguration::Matching(value) => {
                value.pair_count = options.matching_pairs;
                value.show_pinyin = options.matching_show_pinyin;
                value.play_hanzi_audio = options.matching_play_hanzi_audio;
            }
            #[cfg(debug_assertions)]
            ExerciseConfiguration::TestExercise(value) => value.duration_ms = spec.debug_load_ms(),
            ExerciseConfiguration::CharacterHunt(value) => value.difficulty = draft.hunt_difficulty,
            ExerciseConfiguration::MultipleChoice(_) => {}
        }
    }
    session.matching_mistake_tolerance = spec.matching_tolerance();
    session.session_mode = if matches!(draft.length, SessionLength::Endless) {
        SessionMode::Endless
    } else {
        SessionMode::Fixed
    };
    session.configure_quiz_formats(
        &draft.matching_formats,
        &draft.multiple_choice_formats,
        draft.matching_column_order == MatchingColumnOrder::Reversed,
    ).map_err(SessionLaunchError::QuizFormats)?;
    session.initialize_schedule().map_err(SessionLaunchError::InvalidSession)
}
