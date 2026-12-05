use crate::definition::ExternalService;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialCapability {
    Vocabulary,
    Translation,
    Transformation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationKind {
    Vocabulary,
    SavedTranslation,
    SavedTransformation,
}

impl MaterialCapability {
    pub const fn accepts_saved_sentences(self) -> bool {
        matches!(self, Self::Translation | Self::Transformation)
    }

    pub const fn requires_grammar(self) -> bool {
        matches!(self, Self::Transformation)
    }

    pub const fn saved_preparation(self) -> Option<PreparationKind> {
        match self {
            Self::Vocabulary => None,
            Self::Translation => Some(PreparationKind::SavedTranslation),
            Self::Transformation => Some(PreparationKind::SavedTransformation),
        }
    }
}

impl PreparationKind {
    pub fn preparation_services(
        self,
        legacy_services: &'static [ExternalService],
    ) -> &'static [ExternalService] {
        match self {
            Self::Vocabulary => legacy_services,
            Self::SavedTranslation => &[],
            Self::SavedTransformation => &[ExternalService::AiText],
        }
    }
}
