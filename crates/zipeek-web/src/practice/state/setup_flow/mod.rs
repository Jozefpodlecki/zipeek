use zipeek_exercises::listening_choice::ListeningHintVisibility;
use zipeek_exercises::character_builder::AudioPreference;
use zipeek_exercises::word_mosaics::MosaicOptions;
use zipeek_application::practice::{
    AuthoredOptions,
    PracticeExerciseOptions, StrokeAssistance, WritingGuidance,
};
use zipeek_exercises::answer_policy::AnswerPolicy;
use zipeek_exercises::typed_vocabulary::{TypePromptKind, TypedAnswerKind};
use zipeek_exercises::ai_narrative::StoryPinyinVisibility;
use zipeek_exercises::build_hanzi::BuildHanziOptions;
use zipeek_exercises::definition::{
    ExerciseId, configuration_tab, definition as exercise_definition, is_quick_exercise,
};
use zipeek_exercises::material::SentenceSource;
use zipeek_exercises::phrase_builder::PhraseOptions;
use zipeek_pedagogy::writing::{PrefillAmount, WritingCharacterPolicy, WritingMode};

use zipeek_application::practice::GrammarSelection;
use zipeek_exercises::sentence_transformation::AnswerMode;

use std::rc::Rc;

mod navigation;
pub use navigation::SetupNavigation;
pub use vocabulary::PracticeRouteSource;
mod vocabulary;

use yew::Reducible;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::character_hunt::Difficulty as HuntDifficulty;
use zipeek_exercises::practice_draft::{
    HskBand, MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection,
    VocabularySource,
};

use crate::practice::components::setup::flow_navigation::PracticeStep;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseStage {
    Choose,
    Configure,
}

#[derive(Clone, PartialEq)]
pub struct PracticeSetupFlow {
    pub draft: PracticeDraft,
    pub navigation: SetupNavigation,
    pub hsk_standard: u8,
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
    SetSentenceSource(SentenceSource),
    ToggleHskBand(HskBand),
    SelectHskStandard(u8),
    ToggleFormat(ExerciseVariant),
    SetMatchingColumnOrder(MatchingColumnOrder),
    SetMatchingPairs(u8),
    ToggleSelectionCount(zipeek_core::practice::QuizModality, u8),
    SetImageGridSize(u8),
    SetImageCorrectCount(u8),
    SetPassageSentences(u8),
    SetStoryGaps(u8),
    SetStoryPinyin(StoryPinyinVisibility),
    SetReadingPinyin(bool),
    SetConversationPinyin(bool),
    SetDialogueTurns(u8),
    SetChatChoices(u8),
    SetNarrativeGrammar(GrammarSelection),
    SetBuildHanzi(BuildHanziOptions),
    SetMosaic(MosaicOptions),
    SetAuthored(AuthoredOptions),
    SetMatchingShowPinyin(bool),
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
    SetTransformationPatterns(GrammarSelection),
    SetTransformationAnswerMode(AnswerMode),
    SetTransformationShowPinyin(bool),
    SetLength(SessionLength),
    SetTranslationDirection(TranslationDirection),
    SetTranslationShowPinyin(bool),
    SetTranslationShowSlots(bool),
    SetSentenceBuilderShowSlots(bool),
    SetPhraseOptions(PhraseOptions),
    SetTranslationHighlightBoundaryWords(bool),
    SetTranslationPlaySourceAudio(bool),
    SetHuntDifficulty(HuntDifficulty),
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

    fn normalize_session_length(&mut self) {
        if matches!(self.draft.length, SessionLength::Endless)
            && !self.draft.supports_endless_session()
        {
            self.draft.length = SessionLength::Fixed(5);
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
        let mut exercise_options = PracticeExerciseOptions::default();
        match source.as_deref().and_then(PracticeRouteSource::parse) {
            Some(PracticeRouteSource::Acquired(id)) => {
                draft.vocabulary = VocabularySource::AcquiredSet(id);
                draft.exercise_ids.insert(ExerciseId::Matching.as_str().to_owned());
                exercise_options.matching_show_pinyin = false;
                exercise_options.matching_play_hanzi_audio = false;
            }
            Some(PracticeRouteSource::RecallReview) => {
                draft.vocabulary = VocabularySource::RecallReview;
                draft.exercise_ids.insert(ExerciseId::MultipleChoice.as_str().to_owned());
            }
            Some(PracticeRouteSource::Personal(reference)) => {
                draft.vocabulary = VocabularySource::PersonalSet { reference };
            }
            None => {}
        }
        Self {
            draft,
            hsk_standard: 3,
            navigation: SetupNavigation::default(),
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
        match action {
            PracticeSetupAction::LoadProfile {
                draft,
                options,
                advanced,
            } => {
                next.hsk_standard = vocabulary::hsk_standard(&draft.vocabulary);
                next.draft = draft;
                next.exercise_options = options;
                next.navigation.enter(PracticeStep::Summary, advanced);
                next.navigation.active_tab = next.preferred_configuration_tab();
            }
            PracticeSetupAction::SelectPath(advanced) => {
                if !advanced {
                    next.draft
                        .exercise_ids
                        .retain(|id| is_quick_exercise(id.as_str()));
                    next.normalize_session_length();
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
                next.navigation.enter(PracticeStep::Exercises, advanced);
            }
            PracticeSetupAction::SelectStep(step) => {
                if !next.navigation.select_step(step) {
                    return self;
                }
            }
            PracticeSetupAction::SelectExerciseStage(stage) => {
                if !next.navigation.select_exercise_stage(stage, !next.draft.exercise_ids.is_empty()) {
                    return self;
                }
            }
            PracticeSetupAction::Back => next.navigation.back(),
            PracticeSetupAction::Continue => {
                if !next.navigation.continue_to_next_step(!next.draft.exercise_ids.is_empty()) {
                    return self;
                }
            }
            PracticeSetupAction::ToggleExercise(id) => {
                let Some(definition) = exercise_definition(id) else {
                    return self;
                };
                if !next.navigation.advanced
                    && !definition.presentation.quick
                    && definition.identity != ExerciseId::TestExercise
                {
                    return self;
                }
                if let Err(error) = next.draft.toggle_exercise(id) {
                    log::error!("Could not toggle practice exercise: {error:?}");
                    return self;
                }
                next.normalize_session_length();
                if next.draft.has_exercise(id) {
                    next.navigation.active_tab = configuration_tab(id);
                } else if !next.draft.configuration_tabs().contains(&next.navigation.active_tab) {
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
            }
            PracticeSetupAction::SetExercises { ids, selected } => {
                for id in ids {
                    let Some(definition) = exercise_definition(id) else {
                        continue;
                    };
                    if !next.navigation.advanced && !definition.presentation.quick {
                        continue;
                    }
                    if selected {
                        next.draft.exercise_ids.insert(id.to_owned());
                    } else {
                        next.draft.exercise_ids.remove(id);
                    }
                }
                next.normalize_session_length();
                if !next.draft.configuration_tabs().contains(&next.navigation.active_tab) {
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
                if next.draft.exercise_ids.is_empty() {
                    next.navigation.exercise_stage = ExerciseStage::Choose;
                }
            }
            PracticeSetupAction::SelectTab(tab) => {
                if !next.draft.configuration_tabs().contains(&tab) {
                    return self;
                }
                next.navigation.active_tab = tab;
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
                next.exercise_options.narrative.set_passage_sentences(count);
            }
            PracticeSetupAction::SetStoryGaps(count) => {
                next.exercise_options.narrative.set_story_gaps(count);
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
                next.exercise_options.narrative.set_chat_choices(count);
            }
            PracticeSetupAction::SetDialogueTurns(count) => {
                next.exercise_options.narrative.set_dialogue_turns(count);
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
            PracticeSetupAction::ToggleSelectionCount(kind, count) => {
                let counts = &mut next.exercise_options.selection_counts;
                let selected = match kind {
                    zipeek_core::practice::QuizModality::Audio => &mut counts.audio,
                    zipeek_core::practice::QuizModality::Image => &mut counts.image,
                    _ => &mut counts.text,
                };
                *selected = selected.toggled(count);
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
            PracticeSetupAction::SetCharacterBuilderRetry(value) => {
                next.exercise_options.character_builder.answer_policy = AnswerPolicy::from_retry(value);
            }
            PracticeSetupAction::SetTypeExerciseRetry(value) => {
                next.exercise_options.type_exercise.answer_policy = AnswerPolicy::from_retry(value);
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
                next.exercise_options.type_exercise =
                    next.exercise_options.type_exercise.with_prompt_kind(kind);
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
