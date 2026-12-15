use zipeek_plugin_web::practice::instruction::InstructionIcon;
use yew_icons::IconData;
pub use zipeek_exercises::definition::ExerciseCategory;
use zipeek_exercises::definition::{self, ExerciseDefinition};

pub struct ExerciseDescriptor {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub icon: IconData,
    pub tab: &'static str,
    pub category: ExerciseCategory,
}

const fn from_definition(entry: ExerciseDefinition) -> ExerciseDescriptor {
    let p = entry.presentation;
    ExerciseDescriptor {
        id: entry.id(),
        title: p.title,
        description: p.description,
        tab: p.tab,
        category: p.category,
        icon: InstructionIcon::from_catalogue(p.icon),
    }
}
pub(super) static EXERCISES: [ExerciseDescriptor; 21] = [
    from_definition(definition::BUILD_HANZI),
    from_definition(definition::WRITE_HANZI),
    from_definition(definition::MATCHING),
    from_definition(definition::MULTIPLE_CHOICE),
    from_definition(definition::SENTENCE_TRANSLATION),
    from_definition(definition::PHRASE_BUILDER),
    from_definition(definition::STORY_BUILDER),
    from_definition(definition::READING_COMPREHENSION),
    from_definition(definition::CONVERSATION_PRACTICE),
    from_definition(definition::SPEAKING),
    from_definition(definition::LISTENING_CHOICE),
    from_definition(definition::TYPE_EXERCISE),
    from_definition(definition::CHARACTER_BUILDER),
    from_definition(definition::WORD_MOSAICS),
    from_definition(definition::CHARACTER_HUNT),
    from_definition(definition::FILL_BLANK),
    from_definition(definition::AUDIO_DICTATION),
    from_definition(definition::SENTENCE_BUILDER),
    from_definition(definition::SENTENCE_TRANSFORMATION),
    from_definition(definition::SPOT_MISTAKE),
    from_definition(definition::IMAGE_VOCABULARY),
];
#[cfg(debug_assertions)]
static TEST_EXERCISE: ExerciseDescriptor = from_definition(definition::TEST_EXERCISE);
pub fn descriptor(id: &str) -> Option<&'static ExerciseDescriptor> {
    #[cfg(debug_assertions)]
    if id == TEST_EXERCISE.id {
        return Some(&TEST_EXERCISE);
    }
    EXERCISES.iter().find(|entry| entry.id == id)
}
