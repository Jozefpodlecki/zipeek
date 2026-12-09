use crate::practice::options::AuthoredOptions;
use crate::practice::options::MosaicOptions;
use zipeek_exercises::definition::definition as exercise_definition;

use crate::practice::grammar_selection::GrammarSelection;
use crate::practice::options::StrokeAssistance;
use crate::word_sets::WordSetId;
use zipeek_exercises::sentence_transformation::AnswerMode;

use std::rc::Rc;

mod exercise;
mod navigation;
mod vocabulary;

use yew::Reducible;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::character_hunt::Difficulty as HuntDifficulty;
use zipeek_exercises::practice_draft::{
    HskBand, MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection,
    VocabularySource,
};

use crate::practice::components::setup::flow_navigation::PracticeStep;
use crate::practice::options::AnswerPolicy;
use crate::practice::options::AudioPreference;
use crate::practice::options::ListeningHintVisibility;
use crate::practice::options::PracticeExerciseOptions;
use crate::practice::options::TypeExerciseOptions;
use crate::practice::options::TypePromptKind;
use crate::practice::options::TypedAnswerKind;
use crate::practice::options::WritingGuidance;

use zipeek_exercises::definition::is_quick_exercise;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseStage {
    Choose,
    Configure,
}

#[derive(Clone, PartialEq)]
pub struct PracticeSetupFlow {
    pub draft: PracticeDraft,
    pub hsk_standard: u8,
    pub step: PracticeStep,
    pub furthest: PracticeStep,
    pub exercise_stage: ExerciseStage,
    pub advanced: bool,
    pub active_tab: &'static str,
    pub start_error: Option<String>,
    pub exercise_options: PracticeExerciseOptions,
    #[cfg(debug_assertions)]
    pub debug_load_ms: u32,
}

pub enum PracticeSetupAction {
    SelectPath(bool),
    LoadProfile {
        draft: PracticeDraft,
        options: PracticeExerciseOptions,
        advanced: bool,
    },
    SelectStep(PracticeStep),
    SelectExerciseStage(ExerciseStage),
    Back,
    Continue,
    ToggleExercise(&'static str),
    SetExercises {
        ids: Vec<&'static str>,
        selected: bool,
    },
    #[cfg(debug_assertions)]
    SetDebugLoadMs(u32),
    SelectTab(&'static str),
    SetVocabulary(VocabularySource),
    SetSentenceSource(zipeek_exercises::material::SentenceSource),
    ToggleHskBand(HskBand),
    SelectHskStandard(u8),
    ToggleFormat(ExerciseVariant),
    SetMatchingColumnOrder(MatchingColumnOrder),
    SetMatchingPairs(u8),
    SetImageGridSize(u8),
    SetImageCorrectCount(u8),
    SetPassageSentences(u8),
    SetStoryGaps(u8),
    SetStoryPinyin(zipeek_exercises::ai_narrative::StoryPinyinVisibility),
    SetReadingPinyin(bool),
    SetConversationPinyin(bool),
    SetDialogueTurns(u8),
    SetChatChoices(u8),
    SetNarrativeGrammar(GrammarSelection),
    SetBuildHanzi(zipeek_exercises::build_hanzi::BuildHanziOptions),
    SetMosaic(MosaicOptions),
    SetAuthored(AuthoredOptions),
    SetMatchingShowPinyin(bool),
    SetMatchingPlayHanziAudio(bool),
    SetWritingGuidance(WritingGuidance),
    SetWritingMode(zipeek_pedagogy::writing::WritingMode),
    SetWritingPrefill(zipeek_pedagogy::writing::PrefillAmount),
    SetWritingCharacterPolicy(zipeek_pedagogy::writing::WritingCharacterPolicy),
    SetWritingAnimation(bool),
    SetWritingAssistance(StrokeAssistance),
    SetWritingPinyin(bool),
    SetWritingMeaning(bool),
    SetWritingAudio(bool),
    SetListeningPinyin(ListeningHintVisibility),
    SetListeningMeaning(ListeningHintVisibility),
    SetListeningAutoplay(bool),
    SetTransformationPatterns(GrammarSelection),
    SetTransformationAnswerMode(AnswerMode),
    SetTransformationShowPinyin(bool),
    SetLength(SessionLength),
    SetTranslationDirection(TranslationDirection),
    SetTranslationShowPinyin(bool),
    SetTranslationShowSlots(bool),
    SetSentenceBuilderShowSlots(bool),
    SetPhraseOptions(zipeek_exercises::phrase_builder::PhraseOptions),
    SetTranslationHighlightBoundaryWords(bool),
    SetTranslationPlaySourceAudio(bool),
    SetHuntDifficulty(HuntDifficulty),
    StartFailed(Option<String>),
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

impl PracticeSetupFlow {
    pub fn has_debug_test(&self) -> bool {
        cfg!(debug_assertions) && self.draft.has_exercise("test-exercise")
    }

    pub fn test_duration_ms(&self) -> u32 {
        #[cfg(debug_assertions)]
        {
            self.debug_load_ms
        }
        #[cfg(not(debug_assertions))]
        {
            5_000
        }
    }

    fn preferred_configuration_tab(&self) -> &'static str {
        self.draft
            .configuration_tabs()
            .into_iter()
            .find(|tab| *tab != "general")
            .unwrap_or("matching")
    }

    pub fn with_source(source: Option<String>) -> Self {
        let mut draft = PracticeDraft::default();
        draft.exercise_ids.clear();
        draft.length = SessionLength::Fixed(5);
        let acquired = source.as_deref().and_then(|value| value.strip_prefix("acquired:"))
            .and_then(|id| id.parse::<zipeek_core::material::MaterialSetId>().ok());
        let mut exercise_options = PracticeExerciseOptions::default();
        if let Some(id) = acquired {
            draft.vocabulary = VocabularySource::AcquiredSet(id);
            draft.exercise_ids.insert("matching".to_owned());
            exercise_options.matching_show_pinyin = false;
            exercise_options.matching_play_hanzi_audio = false;
        } else if source.as_deref() == Some("recall-review") {
            draft.vocabulary = VocabularySource::RecallReview;
            draft.exercise_ids.insert("multiple-choice".to_owned());
        } else if let Some(reference) = source
            .as_deref()
            .and_then(|value| value.strip_prefix("saved:"))
        {
            if reference.parse::<WordSetId>().is_ok() {
                draft.vocabulary = VocabularySource::PersonalSet {
                    reference: reference.to_owned(),
                };
            }
        }
        Self {
            draft,
            hsk_standard: 3,
            step: PracticeStep::Path,
            furthest: PracticeStep::Path,
            exercise_stage: ExerciseStage::Choose,
            advanced: false,
            active_tab: "matching",
            start_error: None,
            exercise_options,
            #[cfg(debug_assertions)]
            debug_load_ms: 5_000,
        }
    }
}

impl Reducible for PracticeSetupFlow {
    type Action = PracticeSetupAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        next.start_error = None;
        match action {
            PracticeSetupAction::LoadProfile {
                draft,
                options,
                advanced,
            } => {
                next.hsk_standard = match &draft.vocabulary {
                    VocabularySource::Dictionary(filters) => {
                        let two = filters.hsk.iter().any(|band| band.system == 2);
                        let three = filters.hsk.iter().any(|band| band.system == 3);
                        if two && three {
                            0
                        } else if two {
                            2
                        } else {
                            3
                        }
                    }
                    _ => 3,
                };
                next.draft = draft;
                next.exercise_options = options;
                next.advanced = advanced;
                next.step = PracticeStep::Summary;
                next.furthest = PracticeStep::Summary;
                next.exercise_stage = ExerciseStage::Choose;
                next.active_tab = next.preferred_configuration_tab();
            }
            PracticeSetupAction::SelectPath(advanced) => {
                if !advanced {
                    next.draft
                        .exercise_ids
                        .retain(|id| is_quick_exercise(id.as_str()));
                    if matches!(next.draft.length, SessionLength::Endless)
                        && !next.draft.supports_endless_session()
                    {
                        next.draft.length = SessionLength::Fixed(5);
                    }
                    next.active_tab = next.preferred_configuration_tab();
                }
                next.advanced = advanced;
                next.step = PracticeStep::Exercises;
                next.furthest = PracticeStep::Exercises;
                next.exercise_stage = ExerciseStage::Choose;
            }
            PracticeSetupAction::SelectStep(step) => {
                if !navigation::select_step(&mut next, step) {
                    return self;
                }
            }
            PracticeSetupAction::SelectExerciseStage(stage) => {
                if !navigation::select_exercise_stage(&mut next, stage) {
                    return self;
                }
            }
            PracticeSetupAction::Back => navigation::back(&mut next),
            PracticeSetupAction::Continue => {
                if !navigation::continue_to_next_step(&mut next) {
                    return self;
                }
            }
            PracticeSetupAction::ToggleExercise(id) => {
                if exercise_definition(id).is_none()
                    || (!next.advanced && !is_quick_exercise(id) && id != "test-exercise")
                {
                    return self;
                }
                if let Err(error) = next.draft.toggle_exercise(id) {
                    log::error!("Could not toggle practice exercise: {error:?}");
                    return self;
                }
                if matches!(next.draft.length, SessionLength::Endless)
                    && !next.draft.supports_endless_session()
                {
                    next.draft.length = SessionLength::Fixed(5);
                }
                if next.draft.has_exercise(id) {
                    next.active_tab = exercise::configuration_tab(id);
                } else if !next.draft.configuration_tabs().contains(&next.active_tab) {
                    next.active_tab = next.preferred_configuration_tab();
                }
            }
            PracticeSetupAction::SetExercises { ids, selected } => {
                for id in ids {
                    if exercise_definition(id).is_none()
                        || (!next.advanced && !is_quick_exercise(id))
                    {
                        continue;
                    }
                    if selected {
                        next.draft.exercise_ids.insert(id.to_owned());
                    } else {
                        next.draft.exercise_ids.remove(id);
                    }
                }
                if matches!(next.draft.length, SessionLength::Endless)
                    && !next.draft.supports_endless_session()
                {
                    next.draft.length = SessionLength::Fixed(5);
                }
                if !next.draft.configuration_tabs().contains(&next.active_tab) {
                    next.active_tab = next.preferred_configuration_tab();
                }
                if next.draft.exercise_ids.is_empty() {
                    next.exercise_stage = ExerciseStage::Choose;
                }
            }
            PracticeSetupAction::SelectTab(tab) => {
                if !next.draft.configuration_tabs().contains(&tab) {
                    return self;
                }
                next.active_tab = tab;
            }
            #[cfg(debug_assertions)]
            PracticeSetupAction::SetDebugLoadMs(duration) => {
                if (500..=60_000).contains(&duration) {
                    next.debug_load_ms = duration;
                }
            }
            PracticeSetupAction::SetVocabulary(source) => next.draft.vocabulary = source,
            PracticeSetupAction::SetSentenceSource(source) => next.draft.sentence_source = source,
            PracticeSetupAction::ToggleHskBand(band) => {
                vocabulary::toggle_hsk_band(&mut next.draft, band);
            }
            PracticeSetupAction::SelectHskStandard(system) => {
                if !matches!(system, 0 | 2 | 3) {
                    return self;
                }
                if system != 0 && !vocabulary::select_hsk_standard(&mut next.draft, system) {
                    return self;
                }
                next.hsk_standard = system;
            }
            PracticeSetupAction::ToggleFormat(variant) => {
                let enabled = !next.draft.selected_formats().contains(&variant);
                if let Err(error) = next.draft.set_format(variant, enabled) {
                    log::error!("Could not update question format: {error:?}");
                    return self;
                }
            }
            PracticeSetupAction::SetMatchingColumnOrder(order) => {
                next.draft.matching_column_order = order;
            }
            PracticeSetupAction::SetPassageSentences(count) => {
                if (5..=10).contains(&count) {
                    next.exercise_options.narrative.passage_sentences = count;
                    next.exercise_options.narrative.story_gaps =
                        next.exercise_options.narrative.story_gaps.min(count);
                }
            }
            PracticeSetupAction::SetStoryGaps(count) => {
                if (2..=6.min(next.exercise_options.narrative.passage_sentences)).contains(&count) {
                    next.exercise_options.narrative.story_gaps = count;
                }
            }
            PracticeSetupAction::SetStoryPinyin(visibility) => {
                next.exercise_options.narrative.story_pinyin = visibility;
            }
            PracticeSetupAction::SetReadingPinyin(enabled) => {
                next.exercise_options.narrative.reading_pinyin = enabled;
            }
            PracticeSetupAction::SetConversationPinyin(enabled) => {
                next.exercise_options.narrative.conversation_pinyin = enabled;
            }
            PracticeSetupAction::SetNarrativeGrammar(patterns) => {
                if patterns.valid() {
                    next.exercise_options.narrative_patterns = patterns;
                }
            }
            PracticeSetupAction::SetBuildHanzi(options) => {
                if options.valid() {
                    next.exercise_options.build_hanzi = options;
                }
            }
            PracticeSetupAction::SetMosaic(options) => {
                if options.valid() {
                    next.exercise_options.mosaic = options;
                }
            }
            PracticeSetupAction::SetAuthored(options) => {
                if options.valid() {
                    next.exercise_options.authored = options;
                }
            }
            PracticeSetupAction::SetChatChoices(count) => {
                if matches!(count, 2 | 3) {
                    next.exercise_options.narrative.chat_choices = count;
                }
            }
            PracticeSetupAction::SetDialogueTurns(count) => {
                if (5..=10).contains(&count) {
                    next.exercise_options.narrative.dialogue_turns = count;
                }
            }
            PracticeSetupAction::SetMatchingShowPinyin(enabled) => {
                next.exercise_options.matching_show_pinyin = enabled;
            }
            PracticeSetupAction::SetMatchingPlayHanziAudio(enabled) => {
                next.exercise_options.matching_play_hanzi_audio = enabled;
            }
            PracticeSetupAction::SetImageGridSize(size) => {
                let candidate = next.exercise_options.image_vocabulary.with_grid(size);
                if candidate.valid() {
                    next.exercise_options.image_vocabulary = candidate;
                }
            }
            PracticeSetupAction::SetImageCorrectCount(count) => {
                let mut candidate = next.exercise_options.image_vocabulary;
                candidate.correct_count = count;
                if candidate.valid() {
                    next.exercise_options.image_vocabulary = candidate;
                }
            }
            PracticeSetupAction::SetMatchingPairs(count) => {
                if (2..=7).contains(&count) {
                    next.exercise_options.matching_pairs = count;
                }
            }
            PracticeSetupAction::SetWritingMode(mode) => {
                next.exercise_options.write_hanzi.mode = mode
            }
            PracticeSetupAction::SetWritingPrefill(amount) => {
                next.exercise_options.write_hanzi.prefill = amount
            }
            PracticeSetupAction::SetWritingCharacterPolicy(policy) => {
                next.exercise_options.write_hanzi.character_policy = policy;
            }
            PracticeSetupAction::SetWritingGuidance(guidance) => {
                next.exercise_options.write_hanzi.guidance = guidance;
            }
            PracticeSetupAction::SetWritingAssistance(assistance) => {
                next.exercise_options.write_hanzi.assistance = assistance;
            }
            PracticeSetupAction::SetWritingAnimation(animation) => {
                next.exercise_options.write_hanzi.animation = animation;
            }
            PracticeSetupAction::SetWritingPinyin(show) => {
                next.exercise_options.write_hanzi.show_pinyin = show;
            }
            PracticeSetupAction::SetWritingMeaning(show) => {
                next.exercise_options.write_hanzi.show_meaning = show;
            }
            PracticeSetupAction::SetWritingAudio(enabled) => {
                next.exercise_options.write_hanzi.playable_audio = enabled;
            }
            PracticeSetupAction::SetListeningPinyin(visibility) => {
                next.exercise_options.listening_choice.pinyin = visibility;
            }
            PracticeSetupAction::SetListeningMeaning(visibility) => {
                next.exercise_options.listening_choice.meaning = visibility;
            }
            PracticeSetupAction::SetListeningAutoplay(enabled) => {
                next.exercise_options.listening_choice.autoplay = enabled;
            }
            PracticeSetupAction::SetTransformationPatterns(patterns) => {
                if patterns.valid() {
                    next.exercise_options.sentence_transformation.patterns = patterns;
                }
            }
            PracticeSetupAction::SetTransformationAnswerMode(mode) => {
                next.exercise_options.sentence_transformation.answer_mode = mode;
            }
            PracticeSetupAction::SetTransformationShowPinyin(enabled) => {
                next.exercise_options.sentence_transformation.show_pinyin = enabled;
            }
            PracticeSetupAction::SetLength(length) => {
                if matches!(length, SessionLength::Endless)
                    && !next.draft.supports_endless_session()
                {
                    return self;
                }
                next.draft.length = length;
            }
            PracticeSetupAction::SetTranslationDirection(direction) => {
                next.draft.translation.direction = direction;
            }
            PracticeSetupAction::SetPhraseOptions(options) => {
                if !options.valid() {
                    return self;
                }
                next.exercise_options.phrase_builder = options;
            }
            PracticeSetupAction::SetTranslationShowSlots(enabled) => {
                next.exercise_options.translation_show_slots = enabled;
            }
            PracticeSetupAction::SetSentenceBuilderShowSlots(enabled) => {
                next.exercise_options.sentence_builder.show_slots = enabled;
            }
            PracticeSetupAction::SetTranslationShowPinyin(enabled) => {
                next.exercise_options.translation_show_pinyin = enabled;
            }
            PracticeSetupAction::SetTranslationPlaySourceAudio(enabled) => {
                next.exercise_options.translation_play_source_audio = enabled;
            }
            PracticeSetupAction::SetTranslationHighlightBoundaryWords(enabled) => {
                next.exercise_options.translation_highlight_boundary_words = enabled;
            }
            PracticeSetupAction::SetHuntDifficulty(difficulty) => {
                next.draft.hunt_difficulty = difficulty
            }
            PracticeSetupAction::StartFailed(error) => next.start_error = error,
            PracticeSetupAction::SetCharacterBuilderRetry(value) => {
                next.exercise_options.character_builder.answer_policy = if value {
                    AnswerPolicy::RetryUntilCorrect
                } else {
                    AnswerPolicy::Advance
                };
            }
            PracticeSetupAction::SetTypeExerciseRetry(value) => {
                next.exercise_options.type_exercise.answer_policy = if value {
                    AnswerPolicy::RetryUntilCorrect
                } else {
                    AnswerPolicy::Advance
                };
            }
            PracticeSetupAction::SetSentenceBuilderAutoCheck(value) => {
                next.exercise_options.sentence_builder.automatic_check = value;
            }
            PracticeSetupAction::SetSentenceBuilderRetry(value) => {
                next.exercise_options.sentence_builder.retry_incorrect = value;
            }
            PracticeSetupAction::SetCharacterBuilderAutoCheck(value) => {
                next.exercise_options.character_builder.automatic_check = value;
            }
            PracticeSetupAction::SetTypeAnswerKind(kind) => {
                next.exercise_options.type_exercise =
                    next.exercise_options.type_exercise.with_answer_kind(kind);
            }
            PracticeSetupAction::SetTypePromptKind(kind) => {
                let options = &mut next.exercise_options.type_exercise;
                if (TypeExerciseOptions {
                    prompt_kind: kind,
                    ..*options
                })
                .valid()
                {
                    options.prompt_kind = kind;
                }
            }
            PracticeSetupAction::SetTypeExerciseHint(value) => {
                next.exercise_options.type_exercise.show_hint = value;
            }
            PracticeSetupAction::SetCharacterBuilderAudio(value) => {
                next.exercise_options.character_builder.audio = if value {
                    AudioPreference::Manual
                } else {
                    AudioPreference::Hidden
                };
            }
        }
        if next == *self { self } else { Rc::new(next) }
    }
}
