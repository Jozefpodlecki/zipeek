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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_placement_is_stable_for_the_exercise_seed() {
        assert_eq!(ImagePlacement::from_seed(0), ImagePlacement::Left);
        assert_eq!(ImagePlacement::from_seed(1), ImagePlacement::Right);
        assert_eq!(ImagePlacement::from_seed(42), ImagePlacement::Left);
        assert_eq!(ImagePlacement::from_seed(43), ImagePlacement::Right);
    }
}
