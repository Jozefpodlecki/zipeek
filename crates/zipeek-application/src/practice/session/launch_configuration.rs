use super::super::{ExerciseConfiguration, PracticeExerciseOptions, SessionMode};
use super::{PracticeSession, SessionLaunchRequest, SessionPreparationError};
use zipeek_exercises::practice_draft::{
    MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection,
};

impl PracticeExerciseOptions {
    pub(super) fn validate_for_launch(
        &self,
        draft: &PracticeDraft,
    ) -> Result<(), SessionPreparationError> {
        let has = |id: &str| draft.has_exercise(id);
        if (has("phrase-builder") && !self.phrase_builder.valid())
            || (has("build-hanzi") && !self.build_hanzi.valid())
            || (has("word-mosaics") && !self.mosaic.valid())
            || (["fill-blank", "audio-dictation", "spot-mistake", "speaking"]
                .into_iter()
                .any(has)
                && !self.authored.valid())
            || (has("type") && !self.type_exercise.valid())
            || (has("matching") && !(2..=7).contains(&self.matching_pairs))
            || (has("multiple-choice") && !self.selection_counts.valid())
        {
            return Err(SessionPreparationError::InvalidExerciseSettings);
        }
        if has("image-vocabulary") && !self.image_vocabulary.valid() {
            return Err(SessionPreparationError::InvalidImageVocabulary);
        }
        if has("sentence-transformation") && !self.sentence_transformation.valid() {
            return Err(SessionPreparationError::InvalidTransformation);
        }
        if [
            "story-builder",
            "reading-comprehension",
            "conversation-practice",
            "dialogue-response",
        ]
        .into_iter()
        .any(has)
        {
            if !self.narrative_patterns.valid() {
                return Err(SessionPreparationError::InvalidExerciseSettings);
            }
            self.narrative
                .validate()
                .map_err(|error| SessionPreparationError::InvalidNarrative(error.to_owned()))?;
        }
        Ok(())
    }
}

impl ExerciseConfiguration {
    fn apply_launch_options(&mut self, spec: &SessionLaunchRequest) {
        let draft = spec.draft();
        let options = spec.options();
        match self {
            Self::PhraseBuilder(value) => *value = options.phrase_builder,
            Self::BuildHanzi(value) => *value = options.build_hanzi,
            Self::WordMosaics(value) => value.0 = options.mosaic,
            Self::FillBlank(value) => value.0 = options.authored,
            Self::AudioDictation(value) => value.0 = options.authored,
            Self::SpotMistake(value) => value.0 = options.authored,
            Self::Speaking(value) => value.0 = options.authored,
            Self::TypeExercise(value) => *value = options.type_exercise,
            Self::CharacterBuilder(value) => *value = options.character_builder,
            Self::SentenceBuilder(value) => *value = options.sentence_builder,
            Self::ImageVocabulary(value) => *value = options.image_vocabulary,
            Self::ListeningChoice(value) => *value = options.listening_choice,
            Self::WriteHanzi(value) => *value = options.write_hanzi,
            Self::SentenceTransformation(value) => *value = options.sentence_transformation,
            Self::StoryBuilder(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            Self::ReadingComprehension(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            Self::ConversationPractice(value) | Self::DialogueResponse(value) => {
                value.0 = options.narrative;
                value.1 = options.narrative_patterns;
            }
            Self::SentenceTranslation(value) => {
                value.direction = match draft.translation.direction {
                    TranslationDirection::ChineseToEnglish => "zh-to-en",
                    TranslationDirection::EnglishToChinese => "en-to-zh",
                    TranslationDirection::Mixed => "mixed",
                }
                .to_owned();
                value.show_pinyin = options.translation_show_pinyin;
                value.show_slots = options.translation_show_slots;
                value.highlight_boundary_words = options.translation_highlight_boundary_words;
                value.play_source_audio = options.translation_play_source_audio;
            }
            Self::Matching(value) => {
                value.pair_count = options.matching_pairs;
                value.show_pinyin = options.matching_show_pinyin;
                value.play_hanzi_audio = options.matching_play_hanzi_audio;
            }
            #[cfg(debug_assertions)]
            Self::TestExercise(value) => value.duration_ms = spec.debug_load_ms(),
            Self::CharacterHunt(value) => value.difficulty = draft.hunt_difficulty,
            Self::MultipleChoice(value) => value.counts = options.selection_counts,
        }
    }
}

impl PracticeSession {
    pub(super) fn configure_for_launch(
        &mut self,
        spec: &SessionLaunchRequest,
    ) -> Result<(), SessionPreparationError> {
        let draft = spec.draft();
        for configuration in self.exercise_configurations.values_mut() {
            configuration.apply_launch_options(spec);
        }
        self.matching_mistake_tolerance = spec.matching_tolerance();
        self.session_mode = if matches!(draft.length, SessionLength::Endless) {
            SessionMode::Endless
        } else {
            SessionMode::Fixed
        };
        self.configure_quiz_formats(
            &draft.matching_formats,
            &draft.multiple_choice_formats,
            draft.matching_column_order == MatchingColumnOrder::Reversed,
        )
        .map_err(SessionPreparationError::QuizFormats)?;
        self.initialize_schedule()
            .map_err(SessionPreparationError::InvalidSession)
    }
}
