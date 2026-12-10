use crate::Stroke;

/// Mutually exclusive visual phases. Only the session owns assessed progress.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum WritingAnimation {
    #[default]
    Idle,
    Accepting {
        epoch: u64,
        index: usize,
        ink: Stroke,
    },
    Assisting {
        epoch: u64,
        index: usize,
    },
    Demonstrating {
        epoch: u64,
        start: usize,
    },
    FadingDemo {
        epoch: u64,
        start: usize,
    },
}

impl WritingAnimation {
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub fn permits_drawing(&self) -> bool {
        matches!(self, Self::Idle | Self::Demonstrating { .. })
    }
    pub fn replay(&self) -> Option<(u64, usize, bool)> {
        match *self {
            Self::Demonstrating { epoch, start } => Some((epoch, start, false)),
            Self::FadingDemo { epoch, start } => Some((epoch, start, true)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationCompletion {
    Accepting(u64),
    Assisting(u64),
    Demonstrating(u64),
    FadingDemo(u64),
}
