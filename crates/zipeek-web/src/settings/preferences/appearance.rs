use yew::prelude::Classes;
use zipeek_application::preferences::{ExerciseHanziSize, ExerciseHanziSpacing, Preferences};

const fn tile_class(value: ExerciseHanziSize) -> &'static str {
    match value {
        ExerciseHanziSize::Small => "text-lg",
        ExerciseHanziSize::Normal => "text-2xl",
        ExerciseHanziSize::Large => "text-3xl",
        ExerciseHanziSize::ExtraLarge => "text-4xl",
    }
}

const fn prompt_class(value: ExerciseHanziSize) -> &'static str {
    match value {
        ExerciseHanziSize::Small => "text-xl",
        ExerciseHanziSize::Normal => "text-3xl",
        ExerciseHanziSize::Large => "text-4xl",
        ExerciseHanziSize::ExtraLarge => "text-5xl",
    }
}

const fn spacing_class(value: ExerciseHanziSpacing) -> &'static str {
    match value {
        ExerciseHanziSpacing::Normal => "tracking-normal",
        ExerciseHanziSpacing::Relaxed => "tracking-[0.05em]",
        ExerciseHanziSpacing::Wide => "tracking-[0.10em]",
        ExerciseHanziSpacing::ExtraWide => "tracking-[0.18em]",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExerciseTypography {
    pub size: ExerciseHanziSize,
    pub spacing: ExerciseHanziSpacing,
}

impl ExerciseTypography {
    pub fn prompt(self) -> Classes {
        yew::classes!(
            prompt_class(self.size),
            spacing_class(self.spacing),
            "leading-relaxed"
        )
    }
    pub fn tile(self) -> Classes {
        yew::classes!(
            tile_class(self.size),
            spacing_class(self.spacing),
            "leading-relaxed"
        )
    }
}

impl From<&Preferences> for ExerciseTypography {
    fn from(settings: &Preferences) -> Self {
        Self {
            size: settings.exercise_hanzi_size,
            spacing: settings.exercise_hanzi_spacing,
        }
    }
}
