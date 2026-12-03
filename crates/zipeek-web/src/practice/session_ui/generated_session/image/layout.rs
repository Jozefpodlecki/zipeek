#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImagePlacement {
    Left,
    Right,
}

impl ImagePlacement {
    pub fn from_seed(seed: u64) -> Self {
        if seed & 1 == 0 {
            Self::Left
        } else {
            Self::Right
        }
    }

    pub fn image_order(self) -> &'static str {
        match self {
            Self::Left => "lg:order-first",
            Self::Right => "lg:order-last",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

