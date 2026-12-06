use zipeek_core::HskLevel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Curated,
    Hsk(HskLevel),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairCount {
    Four,
    Six,
    Eight,
    Twelve,
}

impl PairCount {
    pub const ALL: [Self; 4] = [Self::Four, Self::Six, Self::Eight, Self::Twelve];

    pub const fn count(self) -> usize {
        match self {
            Self::Four => 4,
            Self::Six => 6,
            Self::Eight => 8,
            Self::Twelve => 12,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundLimit {
    One,
    Three,
    Five,
    Endless,
}

impl RoundLimit {
    pub const ALL: [Self; 4] = [Self::One, Self::Three, Self::Five, Self::Endless];

    pub const fn limit(self) -> Option<usize> {
        match self {
            Self::One => Some(1),
            Self::Three => Some(3),
            Self::Five => Some(5),
            Self::Endless => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontSize {
    Small,
    Medium,
    Large,
}

impl FontSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Small => "S",
            Self::Medium => "M",
            Self::Large => "L",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Self::Small => "text-lg sm:text-2xl",
            Self::Medium => "text-2xl sm:text-3xl",
            Self::Large => "text-3xl sm:text-5xl",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameConfig {
    pub mistake_limit: MistakeLimit,
    pub assistance: Assistance,
    pub reveal_failed: bool,
    pub review_failed: bool,
    pub review_assisted: bool,
    pub source: Source,
    pub pairs: PairCount,
    pub rounds: RoundLimit,
    pub font: FontSize,
    pub pinyin: bool,
    pub audio: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            mistake_limit: MistakeLimit::Two,
            assistance: Assistance::HintThenFail,
            reveal_failed: true,
            review_failed: true,
            review_assisted: true,
            source: Source::Curated,
            pairs: PairCount::Six,
            rounds: RoundLimit::Endless,
            font: FontSize::Medium,
            pinyin: false,
            audio: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigAction {
    MistakeLimit(MistakeLimit),
    Assistance(Assistance),
    Source(Source),
    Pairs(PairCount),
    Rounds(RoundLimit),
    Font(FontSize),
    TogglePinyin,
    ToggleAudio,
    ToggleRevealFailed,
    ToggleReviewFailed,
    ToggleReviewAssisted,
}

impl GameConfig {
    pub fn apply(&mut self, action: ConfigAction) {
        match action {
            ConfigAction::MistakeLimit(value) => self.mistake_limit = value,
            ConfigAction::Assistance(value) => self.assistance = value,
            ConfigAction::Source(value) => self.source = value,
            ConfigAction::Pairs(value) => self.pairs = value,
            ConfigAction::Rounds(value) => self.rounds = value,
            ConfigAction::Font(value) => self.font = value,
            ConfigAction::TogglePinyin => self.pinyin = !self.pinyin,
            ConfigAction::ToggleAudio => self.audio = !self.audio,
            ConfigAction::ToggleRevealFailed => self.reveal_failed = !self.reveal_failed,
            ConfigAction::ToggleReviewFailed => self.review_failed = !self.review_failed,
            ConfigAction::ToggleReviewAssisted => self.review_assisted = !self.review_assisted,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assistance {
    Hint,
    Fail,
    HintThenFail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MistakeLimit {
    Unlimited,
    One,
    Two,
    Three,
    Four,
}

impl MistakeLimit {
    pub const ALL: [Self; 5] = [
        Self::Unlimited,
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
    ];

    pub const fn count(self) -> Option<usize> {
        match self {
            Self::Unlimited => None,
            Self::One => Some(1),
            Self::Two => Some(2),
            Self::Three => Some(3),
            Self::Four => Some(4),
        }
    }
}
