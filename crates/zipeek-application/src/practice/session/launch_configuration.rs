use super::*;
use zipeek_exercises::practice_draft::*;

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
        if !draft.material.valid_grammar() {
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
            self.narrative
                .validate()
                .map_err(|error| SessionPreparationError::InvalidNarrative(error.to_owned()))?;
        }
        Ok(())
    }
}

impl ExerciseConfiguration {
    pub fn for_launch(exercise_id: &str, spec: &SessionLaunchRequest) -> Self {
        Self::for_draft(exercise_id, spec.draft(), spec.options(), {
            #[cfg(debug_assertions)]
            {
                spec.debug_load_ms()
            }
            #[cfg(not(debug_assertions))]
            {
                0
            }
        })
    }

    pub fn for_draft(
        exercise_id: &str,
        draft: &PracticeDraft,
        options: PracticeExerciseOptions,
        debug_load_ms: u32,
    ) -> Self {
        let mut configuration = Self::for_exercise(exercise_id);
        configuration.apply_draft_options(draft, options, debug_load_ms);
        match &mut configuration {
            Self::Matching(value) => {
                value.formats = draft
                    .matching_formats
                    .iter()
                    .map(|variant| variant.seed_token().to_owned())
                    .collect();
                value.reverse_matching =
                    draft.matching_column_order == MatchingColumnOrder::Reversed;
            }
            Self::MultipleChoice(value) => {
                value.formats = draft
                    .multiple_choice_formats
                    .iter()
                    .map(|variant| variant.seed_token().to_owned())
                    .collect();
            }
            _ => {}
        }
        configuration
    }

    fn apply_draft_options(
        &mut self,
        draft: &PracticeDraft,
        options: PracticeExerciseOptions,
        debug_load_ms: u32,
    ) {
        #[cfg(not(debug_assertions))]
        let _ = debug_load_ms;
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
            }
            Self::ReadingComprehension(value) => {
                value.0 = options.narrative;
            }
            Self::ConversationPractice(value) | Self::DialogueResponse(value) => {
                value.0 = options.narrative;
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
            Self::TestExercise(value) => value.duration_ms = debug_load_ms,
            Self::CharacterHunt(value) => value.difficulty = draft.hunt_difficulty,
            Self::MultipleChoice(value) => {
                value.counts = options.selection_counts;
                value.show_pinyin = options.selection_show_pinyin;
                value.play_hanzi_audio = options.selection_play_hanzi_audio;
                value.autoplay_audio = options.selection_autoplay_audio;
            }
        }
    }
}

impl PracticeSession {
    pub(super) fn configure_for_launch(
        &mut self,
        spec: &SessionLaunchRequest,
    ) -> Result<(), SessionPreparationError> {
        let draft = spec.draft();
        self.material = draft.material.clone();
        for (code, configuration) in &mut self.exercise_configurations {
            *configuration = ExerciseConfiguration::for_launch(code, spec);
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
