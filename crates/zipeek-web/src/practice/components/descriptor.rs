use yew_icons::IconData;
pub use zipeek_exercises::definition::ExerciseCategory;
use zipeek_exercises::definition::{self, ExerciseDefinition, ExerciseIcon};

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
        icon: match p.icon {
            ExerciseIcon::BookOpen => IconData::LUCIDE_BOOK_OPEN,
            ExerciseIcon::FileText => IconData::LUCIDE_FILE_TEXT,
            ExerciseIcon::GraduationCap => IconData::LUCIDE_GRADUATION_CAP,
            ExerciseIcon::Grid => IconData::LUCIDE_GRID,
            ExerciseIcon::Headphones => IconData::LUCIDE_HEADPHONES,
            ExerciseIcon::Image => IconData::LUCIDE_IMAGE,
            ExerciseIcon::Keyboard => IconData::LUCIDE_KEYBOARD,
            ExerciseIcon::Languages => IconData::LUCIDE_LANGUAGES,
            ExerciseIcon::Layers => IconData::LUCIDE_LAYERS,
            ExerciseIcon::LayoutGrid => IconData::LUCIDE_LAYOUT_GRID,
            ExerciseIcon::MessageCircle => IconData::LUCIDE_MESSAGE_CIRCLE,
            ExerciseIcon::Mic => IconData::LUCIDE_MIC,
            ExerciseIcon::Pencil => IconData::LUCIDE_PENCIL,
            ExerciseIcon::Puzzle => IconData::LUCIDE_PUZZLE,
            ExerciseIcon::Search => IconData::LUCIDE_SEARCH,
            ExerciseIcon::Shuffle => IconData::LUCIDE_SHUFFLE,
            ExerciseIcon::Volume2 => IconData::LUCIDE_VOLUME_2,
        },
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
