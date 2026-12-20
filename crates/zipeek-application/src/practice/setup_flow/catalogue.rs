use zipeek_core::practice::ExerciseVariant;
use zipeek_db::practice::*;
use zipeek_exercises::practice_draft::*;

use super::PracticeSetupFlow;
use crate::practice::*;

impl PracticeSetupFlow {
    pub fn apply_catalogue_defaults<'a>(
        &mut self,
        definitions: impl IntoIterator<Item = &'a ExerciseDefinitionRecord>,
    ) -> Result<(), CatalogueConfigurationError> {
        let mut next = self.clone();
        let mut passage_sentences = None;
        let mut conversation_pinyin = None;
        for definition in definitions {
            let configuration = ExerciseConfiguration::from_catalogue(
                definition, None, &ExerciseParameterOverrides::new(),
            )?;
            let shared_passage = match &configuration {
                ExerciseConfiguration::StoryBuilder(value) => Some(value.0.passage_sentences),
                ExerciseConfiguration::ReadingComprehension(value) => Some(value.0.passage_sentences),
                _ => None,
            };
            let shared_conversation = match &configuration {
                ExerciseConfiguration::ConversationPractice(value) | ExerciseConfiguration::DialogueResponse(value) => Some(value.0.conversation_pinyin),
                _ => None,
            };
            if let Some(value) = shared_passage {
                if passage_sentences.replace(value).is_some_and(|previous| previous != value) {
                    return Err(CatalogueConfigurationError::InvalidBinding("conflicting passage length defaults".into()));
                }
            }
            if let Some(value) = shared_conversation {
                if conversation_pinyin.replace(value).is_some_and(|previous| previous != value) {
                    return Err(CatalogueConfigurationError::InvalidBinding("conflicting conversation reading defaults".into()));
                }
            }
            next.apply_catalogue_configuration(configuration)?;
        }
        *self = next;
        Ok(())
    }

    pub fn apply_catalogue_configuration(
        &mut self,
        configuration: ExerciseConfiguration,
    ) -> Result<(), CatalogueConfigurationError> {
        let options = &mut self.exercise_options;
        match configuration {
            ExerciseConfiguration::Matching(value) => {
                self.draft.matching_formats = value.formats.iter().map(|format| {
                    ExerciseVariant::from_seed_token(format).ok_or_else(|| {
                        CatalogueConfigurationError::InvalidBinding(format.clone())
                    })
                }).collect::<Result<_, _>>()?;
                self.draft.matching_column_order = if value.reverse_matching {
                    MatchingColumnOrder::Reversed
                } else {
                    MatchingColumnOrder::Standard
                };
                options.matching_pairs = value.pair_count;
                options.matching_show_pinyin = value.show_pinyin;
                options.matching_play_hanzi_audio = value.play_hanzi_audio;
            }
            ExerciseConfiguration::MultipleChoice(value) => {
                self.draft.multiple_choice_formats = value.formats.iter().map(|format| {
                    ExerciseVariant::from_seed_token(format).ok_or_else(|| {
                        CatalogueConfigurationError::InvalidBinding(format.clone())
                    })
                }).collect::<Result<_, _>>()?;
                options.selection_counts = value.counts;
                options.selection_show_pinyin = value.show_pinyin;
                options.selection_play_hanzi_audio = value.play_hanzi_audio;
                options.selection_autoplay_audio = value.autoplay_audio;
            }
            ExerciseConfiguration::SentenceTranslation(value) => {
                self.draft.translation.direction = match value.direction.as_str() {
                    "zh-to-en" => TranslationDirection::ChineseToEnglish,
                    "en-to-zh" => TranslationDirection::EnglishToChinese,
                    "mixed" => TranslationDirection::Mixed,
                    _ => return Err(CatalogueConfigurationError::InvalidBinding(value.direction)),
                };
                options.translation_show_pinyin = value.show_pinyin;
                options.translation_show_slots = value.show_slots;
                options.translation_highlight_boundary_words = value.highlight_boundary_words;
                options.translation_play_source_audio = value.play_source_audio;
            }
            ExerciseConfiguration::CharacterHunt(value) => self.draft.hunt_difficulty = value.difficulty,
            ExerciseConfiguration::BuildHanzi(value) => options.build_hanzi = value,
            ExerciseConfiguration::WriteHanzi(value) => options.write_hanzi = value,
            ExerciseConfiguration::CharacterBuilder(value) => options.character_builder = value,
            ExerciseConfiguration::SentenceBuilder(value) => options.sentence_builder = value,
            ExerciseConfiguration::TypeExercise(value) => options.type_exercise = value,
            ExerciseConfiguration::ImageVocabulary(value) => options.image_vocabulary = value,
            ExerciseConfiguration::ListeningChoice(value) => options.listening_choice = value,
            ExerciseConfiguration::PhraseBuilder(value) => options.phrase_builder = value,
            ExerciseConfiguration::SentenceTransformation(value) => options.sentence_transformation = value,
            ExerciseConfiguration::WordMosaics(value) => options.mosaic = value.0,
            ExerciseConfiguration::StoryBuilder(value) => {
                options.narrative.passage_sentences = value.0.passage_sentences;
                options.narrative.story_gaps = value.0.story_gaps;
                options.narrative.story_pinyin = value.0.story_pinyin;
            }
            ExerciseConfiguration::ReadingComprehension(value) => {
                options.narrative.passage_sentences = value.0.passage_sentences;
                options.narrative.reading_pinyin = value.0.reading_pinyin;
            }
            ExerciseConfiguration::ConversationPractice(value) => {
                options.narrative.dialogue_turns = value.0.dialogue_turns;
                options.narrative.conversation_pinyin = value.0.conversation_pinyin;
            }
            ExerciseConfiguration::DialogueResponse(value) => {
                options.narrative.chat_choices = value.0.chat_choices;
                options.narrative.conversation_pinyin = value.0.conversation_pinyin;
            }
            ExerciseConfiguration::FillBlank(value) => {
                options.authored.cloze_grammar = value.0.cloze_grammar;
                options.authored.cloze_mode = value.0.cloze_mode;
                options.authored.cloze_meaning = value.0.cloze_meaning;
            }
            ExerciseConfiguration::SpotMistake(value) => {
                options.authored.mistake_mode = value.0.mistake_mode;
                options.authored.mistake_meaning = value.0.mistake_meaning;
            }
            ExerciseConfiguration::AudioDictation(value) => {
                options.authored.dictation_replays = value.0.dictation_replays;
                options.authored.dictation_strict = value.0.dictation_strict;
            }
            ExerciseConfiguration::Speaking(value) => {
                options.authored.speaking_pinyin = value.0.speaking_pinyin;
                options.authored.speaking_meaning = value.0.speaking_meaning;
            }
            #[cfg(debug_assertions)]
            ExerciseConfiguration::TestExercise(value) => self.debug_load_ms = value.duration_ms,
        }
        Ok(())
    }
}
