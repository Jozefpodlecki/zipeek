#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrammarFamily {
    Comparison,
    Condition,
    CauseAndEffect,
    Contrast,
    Aspect,
    Disposal,
    Passive,
    Complement,
    Intention,
    Quantity,
    Other,
}

impl GrammarFamily {
    pub fn label(self) -> &'static str {
        match self {
            Self::Comparison => "Comparison",
            Self::Condition => "Condition",
            Self::CauseAndEffect => "Cause and effect",
            Self::Contrast => "Contrast",
            Self::Aspect => "Aspect / time",
            Self::Disposal => "把 construction",
            Self::Passive => "Passive",
            Self::Complement => "Complement",
            Self::Intention => "Intention",
            Self::Quantity => "Quantity / measure words",
            Self::Other => "Other structure (AI identified)",
        }
    }
}

