use super::*;
use zipeek_core::practice::QuizModality;
use zipeek_exercises::ai_narrative::StoryPinyinVisibility;
use zipeek_exercises::answer_policy::AnswerPolicy;
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_exercises::build_hanzi::*;
use zipeek_exercises::character_builder::AudioPreference;
use zipeek_exercises::listening_choice::ListeningHintVisibility;
use zipeek_exercises::phrase_builder::*;
use zipeek_exercises::sentence_transformation::AnswerMode;
use zipeek_exercises::typed_vocabulary::*;
use zipeek_exercises::word_mosaics::MosaicOptions;
use zipeek_pedagogy::writing::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseOptionEdit {
    SetMatchingPairs(u8),
    ToggleSelectionCount(QuizModality, u8),
    SetImageGridSize(u8),
    SetImageCorrectCount(u8),
    SetPassageSentences(u8),
    SetStoryGaps(u8),
    SetStoryPinyin(StoryPinyinVisibility),
    SetReadingPinyin(bool),
    SetConversationPinyin(bool),
    SetDialogueTurns(u8),
    SetChatChoices(u8),
    SetBuildHanzi(BuildHanziEdit),
    SetMosaic(MosaicEdit),
    SetAuthored(AuthoredEdit),
    SetMatchingShowPinyin(bool),
    SetSelectionShowPinyin(bool),
    SetSelectionPlayHanziAudio(bool),
    SetSelectionAutoplayAudio(bool),
    SetMatchingPlayHanziAudio(bool),
    SetWritingGuidance(WritingGuidance),
    SetWritingMode(WritingMode),
    SetWritingPrefill(PrefillAmount),
    SetWritingCharacterPolicy(WritingCharacterPolicy),
    SetWritingAnimation(bool),
    SetWritingAssistance(StrokeAssistance),
    SetWritingPinyin(bool),
    SetWritingMeaning(bool),
    SetWritingAudio(bool),
    SetListeningPinyin(ListeningHintVisibility),
    SetListeningMeaning(ListeningHintVisibility),
    SetListeningAutoplay(bool),
    SetTransformationAnswerMode(AnswerMode),
    SetTransformationShowPinyin(bool),
    SetTranslationShowPinyin(bool),
    SetTranslationShowSlots(bool),
    SetSentenceBuilderShowSlots(bool),
    SetSentenceBuilderTileAudio(bool),
    SetSentenceBuilderSentenceAudio(bool),
    SetPhraseOptions(PhraseEdit),
    SetTranslationHighlightBoundaryWords(bool),
    SetTranslationPlaySourceAudio(bool),
    SetCharacterBuilderRetry(bool),
    SetTypeExerciseRetry(bool),
    SetCharacterBuilderAudio(bool),
    SetCharacterBuilderAutoCheck(bool),
    SetSentenceBuilderAutoCheck(bool),
    SetSentenceBuilderRetry(bool),
    SetTypeExerciseHint(bool),
    SetTypePromptKind(TypePromptKind),
    SetTypeAnswerKind(TypedAnswerKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildHanziEdit {
    Mode(AssemblyMode),
    Distractors(u8),
    Complexity(u8),
    Pinyin(bool),
    Meaning(bool),
    Audio(bool),
}

impl BuildHanziEdit {
    fn apply(self, options: &mut BuildHanziOptions) {
        let mut candidate = *options;
        match self {
            Self::Mode(value) => candidate.mode = value,
            Self::Distractors(value) => candidate.distractors = value,
            Self::Complexity(value) => candidate.complexity = value,
            Self::Pinyin(value) => candidate.show_pinyin = value,
            Self::Meaning(value) => candidate.show_meaning = value,
            Self::Audio(value) => candidate.audio = value,
        }
        if candidate.valid() {
            *options = candidate;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MosaicEdit {
    Pairs(u8),
    Length(u8),
    Pinyin(bool),
}

impl MosaicEdit {
    fn apply(self, options: &mut MosaicOptions) {
        let mut candidate = *options;
        match self {
            Self::Pairs(value) => candidate.pairs = value,
            Self::Length(value) => candidate.length = value,
            Self::Pinyin(value) => candidate.pinyin = value,
        }
        if candidate.valid() {
            *options = candidate;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthoredEdit {
    ClozeMeaning(bool),
    ClozeGrammar(u8),
    ClozeMode(u8),
    MistakeMeaning(bool),
    MistakeMode(u8),
    DictationReplays(u8),
    DictationStrict(bool),
    SpeakingPinyin(bool),
    SpeakingMeaning(bool),
}

impl AuthoredEdit {
    fn apply(self, options: &mut AuthoredOptions) {
        let mut candidate = *options;
        match self {
            Self::ClozeMeaning(value) => candidate.cloze_meaning = value,
            Self::ClozeGrammar(value) => candidate.cloze_grammar = value,
            Self::ClozeMode(value) => candidate.cloze_mode = value,
            Self::MistakeMeaning(value) => candidate.mistake_meaning = value,
            Self::MistakeMode(value) => candidate.mistake_mode = value,
            Self::DictationReplays(value) => candidate.dictation_replays = value,
            Self::DictationStrict(value) => candidate.dictation_strict = value,
            Self::SpeakingPinyin(value) => candidate.speaking_pinyin = value,
            Self::SpeakingMeaning(value) => candidate.speaking_meaning = value,
        }
        if candidate.valid() {
            *options = candidate;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhraseEdit {
    Granularity(PhraseGranularity),
    Layout(PhraseLayout),
    Distractors(u8),
    Target(bool),
    Pinyin(bool),
    Hint(bool),
}

impl PhraseEdit {
    fn apply(self, options: &mut PhraseOptions) {
        let mut candidate = *options;
        match self {
            Self::Granularity(value) => candidate.granularity = value,
            Self::Layout(value) => candidate.layout = value,
            Self::Distractors(value) => candidate.distractors = value,
            Self::Target(value) => candidate.show_target = value,
            Self::Pinyin(value) => candidate.show_pinyin = value,
            Self::Hint(value) => candidate.enable_hint = value,
        }
        if candidate.valid() {
            *options = candidate;
        }
    }
}

impl PracticeExerciseOptions {
    pub fn apply_edit(&mut self, edit: ExerciseOptionEdit) {
        match edit {
            ExerciseOptionEdit::SetPassageSentences(count) => {
                self.narrative.set_passage_sentences(count);
            }
            ExerciseOptionEdit::SetStoryGaps(count) => {
                self.narrative.set_story_gaps(count);
            }
            ExerciseOptionEdit::SetStoryPinyin(visibility) => {
                self.narrative.story_pinyin = visibility;
            }
            ExerciseOptionEdit::SetReadingPinyin(enabled) => {
                self.narrative.reading_pinyin = enabled;
            }
            ExerciseOptionEdit::SetConversationPinyin(enabled) => {
                self.narrative.conversation_pinyin = enabled;
            }
            ExerciseOptionEdit::SetBuildHanzi(edit) => edit.apply(&mut self.build_hanzi),
            ExerciseOptionEdit::SetMosaic(edit) => edit.apply(&mut self.mosaic),
            ExerciseOptionEdit::SetAuthored(edit) => edit.apply(&mut self.authored),
            ExerciseOptionEdit::SetChatChoices(count) => {
                self.narrative.set_chat_choices(count);
            }
            ExerciseOptionEdit::SetDialogueTurns(count) => {
                self.narrative.set_dialogue_turns(count);
            }
            ExerciseOptionEdit::SetSelectionShowPinyin(enabled) => self.selection_show_pinyin = enabled,
            ExerciseOptionEdit::SetSelectionPlayHanziAudio(enabled) => self.selection_play_hanzi_audio = enabled,
            ExerciseOptionEdit::SetSelectionAutoplayAudio(enabled) => self.selection_autoplay_audio = enabled,
            ExerciseOptionEdit::SetMatchingShowPinyin(enabled) => {
                self.matching_show_pinyin = enabled;
            }
            ExerciseOptionEdit::SetMatchingPlayHanziAudio(enabled) => {
                self.matching_play_hanzi_audio = enabled;
            }
            ExerciseOptionEdit::SetImageGridSize(size) => {
                let candidate = self.image_vocabulary.with_grid(size);
                if candidate.valid() {
                    self.image_vocabulary = candidate;
                }
            }
            ExerciseOptionEdit::SetImageCorrectCount(count) => {
                let mut candidate = self.image_vocabulary;
                candidate.correct_count = count;
                if candidate.valid() {
                    self.image_vocabulary = candidate;
                }
            }
            ExerciseOptionEdit::ToggleSelectionCount(kind, count) => {
                let counts = &mut self.selection_counts;
                let selected = match kind {
                    QuizModality::Audio => &mut counts.audio,
                    QuizModality::Image => &mut counts.image,
                    _ => &mut counts.text,
                };
                *selected = selected.toggled(count);
            }
            ExerciseOptionEdit::SetMatchingPairs(count) => {
                if (2..=7).contains(&count) {
                    self.matching_pairs = count;
                }
            }
            ExerciseOptionEdit::SetWritingMode(mode) => self.write_hanzi.mode = mode,
            ExerciseOptionEdit::SetWritingPrefill(amount) => self.write_hanzi.prefill = amount,
            ExerciseOptionEdit::SetWritingCharacterPolicy(policy) => {
                self.write_hanzi.character_policy = policy;
            }
            ExerciseOptionEdit::SetWritingGuidance(guidance) => {
                self.write_hanzi.guidance = guidance;
            }
            ExerciseOptionEdit::SetWritingAssistance(assistance) => {
                self.write_hanzi.assistance = assistance;
            }
            ExerciseOptionEdit::SetWritingAnimation(animation) => {
                self.write_hanzi.animation = animation;
            }
            ExerciseOptionEdit::SetWritingPinyin(show) => {
                self.write_hanzi.show_pinyin = show;
            }
            ExerciseOptionEdit::SetWritingMeaning(show) => {
                self.write_hanzi.show_meaning = show;
            }
            ExerciseOptionEdit::SetWritingAudio(enabled) => {
                self.write_hanzi.playable_audio = enabled;
            }
            ExerciseOptionEdit::SetListeningPinyin(visibility) => {
                self.listening_choice.pinyin = visibility;
            }
            ExerciseOptionEdit::SetListeningMeaning(visibility) => {
                self.listening_choice.meaning = visibility;
            }
            ExerciseOptionEdit::SetListeningAutoplay(enabled) => {
                self.listening_choice.autoplay = enabled;
            }
            ExerciseOptionEdit::SetTransformationAnswerMode(mode) => {
                self.sentence_transformation.answer_mode = mode;
            }
            ExerciseOptionEdit::SetTransformationShowPinyin(enabled) => {
                self.sentence_transformation.show_pinyin = enabled;
            }
            ExerciseOptionEdit::SetPhraseOptions(edit) => edit.apply(&mut self.phrase_builder),
            ExerciseOptionEdit::SetTranslationShowSlots(enabled) => {
                self.translation_show_slots = enabled;
            }
            ExerciseOptionEdit::SetSentenceBuilderShowSlots(enabled) => {
                self.sentence_builder.show_slots = enabled;
            }
            ExerciseOptionEdit::SetSentenceBuilderTileAudio(enabled) => {
                self.sentence_builder.play_tile_audio = enabled;
            }
            ExerciseOptionEdit::SetSentenceBuilderSentenceAudio(enabled) => {
                self.sentence_builder.play_sentence_audio = enabled;
            }
            ExerciseOptionEdit::SetTranslationShowPinyin(enabled) => {
                self.translation_show_pinyin = enabled;
            }
            ExerciseOptionEdit::SetTranslationPlaySourceAudio(enabled) => {
                self.translation_play_source_audio = enabled;
            }
            ExerciseOptionEdit::SetTranslationHighlightBoundaryWords(enabled) => {
                self.translation_highlight_boundary_words = enabled;
            }
            ExerciseOptionEdit::SetCharacterBuilderRetry(value) => {
                self.character_builder.answer_policy = AnswerPolicy::from_retry(value);
            }
            ExerciseOptionEdit::SetTypeExerciseRetry(value) => {
                self.type_exercise.answer_policy = AnswerPolicy::from_retry(value);
            }
            ExerciseOptionEdit::SetSentenceBuilderAutoCheck(value) => {
                self.sentence_builder.automatic_check = value;
            }
            ExerciseOptionEdit::SetSentenceBuilderRetry(value) => {
                self.sentence_builder.retry_incorrect = value;
            }
            ExerciseOptionEdit::SetCharacterBuilderAutoCheck(value) => {
                self.character_builder.automatic_check = value;
            }
            ExerciseOptionEdit::SetTypeAnswerKind(kind) => {
                self.type_exercise = self.type_exercise.with_answer_kind(kind);
            }
            ExerciseOptionEdit::SetTypePromptKind(kind) => {
                self.type_exercise = self.type_exercise.with_prompt_kind(kind);
            }
            ExerciseOptionEdit::SetTypeExerciseHint(value) => {
                self.type_exercise.show_hint = value;
            }
            ExerciseOptionEdit::SetCharacterBuilderAudio(value) => {
                self.character_builder.audio = if value {
                    AudioPreference::Manual
                } else {
                    AudioPreference::Hidden
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice::PracticeExerciseOptions;

    #[test]
    fn field_edits_preserve_other_settings() {
        let mut options = PracticeExerciseOptions::default();
        options.apply_edit(ExerciseOptionEdit::SetBuildHanzi(
            BuildHanziEdit::Distractors(3),
        ));
        options.apply_edit(ExerciseOptionEdit::SetBuildHanzi(BuildHanziEdit::Pinyin(
            false,
        )));
        options.apply_edit(ExerciseOptionEdit::SetMosaic(MosaicEdit::Pairs(2)));
        options.apply_edit(ExerciseOptionEdit::SetMosaic(MosaicEdit::Pinyin(true)));
        options.apply_edit(ExerciseOptionEdit::SetAuthored(AuthoredEdit::ClozeGrammar(
            2,
        )));
        options.apply_edit(ExerciseOptionEdit::SetAuthored(
            AuthoredEdit::SpeakingMeaning(false),
        ));
        options.apply_edit(ExerciseOptionEdit::SetPhraseOptions(
            PhraseEdit::Distractors(8),
        ));
        options.apply_edit(ExerciseOptionEdit::SetPhraseOptions(PhraseEdit::Hint(
            false,
        )));
        assert_eq!(options.build_hanzi.distractors, 3);
        assert!(!options.build_hanzi.show_pinyin);
        assert_eq!(options.mosaic.pairs, 2);
        assert!(options.mosaic.pinyin);
        assert_eq!(options.authored.cloze_grammar, 2);
        assert!(!options.authored.speaking_meaning);
        assert_eq!(options.phrase_builder.distractors, 8);
        assert!(!options.phrase_builder.enable_hint);
    }

    #[test]
    fn invalid_field_edits_leave_configuration_unchanged() {
        let original = PracticeExerciseOptions::default();
        let mut options = original;
        options.apply_edit(ExerciseOptionEdit::SetBuildHanzi(
            BuildHanziEdit::Complexity(4),
        ));
        options.apply_edit(ExerciseOptionEdit::SetMosaic(MosaicEdit::Pairs(1)));
        options.apply_edit(ExerciseOptionEdit::SetAuthored(
            AuthoredEdit::DictationReplays(4),
        ));
        options.apply_edit(ExerciseOptionEdit::SetPhraseOptions(
            PhraseEdit::Distractors(3),
        ));
        assert_eq!(options, original);
    }
}
