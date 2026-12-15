use crate::definition::ExternalService;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialCapability {
    Vocabulary,
    Authored,
    SentenceBuilder,
    Narrative,
    Translation,
    Transformation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationKind {
    Vocabulary,
    Authored,
    SavedBuilder,
    SavedTranslation,
    SavedTransformation,
}

impl MaterialCapability {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Authored => "authored",
            Self::SentenceBuilder => "sentence_builder",
            Self::Narrative => "narrative",
            Self::Translation => "translation",
            Self::Transformation => "transformation",
        }
    }

    pub const fn accepts_saved_sentences(self) -> bool {
        matches!(self, Self::Translation | Self::Transformation)
    }

    pub const fn requires_grammar(self) -> bool {
        matches!(self, Self::Transformation)
    }

    pub const fn uses_narrative_grammar(self) -> bool {
        matches!(self, Self::Narrative)
    }

    pub const fn default_preparation(self) -> PreparationKind {
        match self {
            Self::Authored | Self::SentenceBuilder => PreparationKind::Authored,
            _ => PreparationKind::Vocabulary,
        }
    }

    pub const fn saved_preparation(self) -> Option<PreparationKind> {
        match self {
            Self::Vocabulary | Self::Authored | Self::Narrative => None,
            Self::SentenceBuilder => Some(PreparationKind::SavedBuilder),
            Self::Translation => Some(PreparationKind::SavedTranslation),
            Self::Transformation => Some(PreparationKind::SavedTransformation),
        }
    }
}

impl PreparationKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Authored => "authored",
            Self::SavedBuilder => "saved_builder",
            Self::SavedTranslation => "saved_translation",
            Self::SavedTransformation => "saved_transformation",
        }
    }

    pub fn preparation_services(
        self,
        legacy_services: &'static [ExternalService],
    ) -> &'static [ExternalService] {
        match self {
            Self::Vocabulary | Self::Authored => legacy_services,
            Self::SavedBuilder | Self::SavedTranslation => &[],
            Self::SavedTransformation => &[ExternalService::AiText],
        }
    }
}
