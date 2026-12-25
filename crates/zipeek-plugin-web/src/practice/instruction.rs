use zipeek_exercises::definition::{definition, ExerciseIcon};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionIcon {
    Exercise(&'static str),
    Speak,
}

#[derive(Properties, PartialEq)]
pub struct ExerciseInstructionProps {
    pub icon: InstructionIcon,
    pub text: AttrValue,
}

#[function_component(ExerciseInstruction)]
pub(super) fn exercise_instruction(props: &ExerciseInstructionProps) -> Html {
    let icon = props.icon.data();
    html! {
        <div
            class="flex items-center gap-3"
            data-practice-instruction=""
        >
            <span
                class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent"
                aria-hidden="true"
            >
                <Icon
                    data={icon}
                    width="22"
                    height="22"
                />
            </span>
            <p class="font-medium text-ink">{&props.text}</p>
        </div>
    }
}

impl InstructionIcon {
    pub fn data(self) -> IconData {
        match self {
            Self::Exercise(id) => definition(id).map_or(IconData::LUCIDE_LIST, |entry| {
                Self::from_catalogue(entry.presentation.icon)
            }),
            Self::Speak => IconData::LUCIDE_MIC,
        }
    }

    pub const fn from_catalogue(icon: ExerciseIcon) -> IconData {
        match icon {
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
        }
    }
}
