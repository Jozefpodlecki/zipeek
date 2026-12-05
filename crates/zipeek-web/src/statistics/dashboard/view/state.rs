use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DashboardTab {
    #[default]
    Overview,
    Activity,
    Vocabulary,
    Characters,
    Grammar,
    Skills,
    Games,
    Review,
    History,
    Insights,
}

impl DashboardTab {
    pub const PRIMARY: [Self; 5] = [
        Self::Overview,
        Self::Vocabulary,
        Self::Skills,
        Self::Review,
        Self::History,
    ];

    pub const fn group(self) -> Self {
        match self {
            Self::Overview | Self::Activity | Self::Insights => Self::Overview,
            Self::Vocabulary | Self::Characters => Self::Vocabulary,
            Self::Skills | Self::Grammar | Self::Games => Self::Skills,
            Self::Review => Self::Review,
            Self::History => Self::History,
        }
    }

    pub const fn group_label(self) -> &'static str {
        match self.group() {
            Self::Vocabulary => "Recognition",
            group => group.label(),
        }
    }

    pub fn secondary(self) -> &'static [Self] {
        match self.group() {
            Self::Overview => &[Self::Overview, Self::Activity, Self::Insights],
            Self::Vocabulary => &[Self::Vocabulary, Self::Characters],
            Self::Skills => &[Self::Skills, Self::Grammar, Self::Games],
            _ => &[],
        }
    }

    pub const fn icon(self) -> yew_icons::IconData {
        use yew_icons::IconData;
        match self.group() {
            Self::Overview => IconData::LUCIDE_LAYOUT_GRID,
            Self::Vocabulary => IconData::LUCIDE_BOOK_OPEN,
            Self::Skills => IconData::LUCIDE_ACTIVITY,
            Self::Review => IconData::LUCIDE_REFRESH_CW,
            Self::History => IconData::LUCIDE_HISTORY,
            _ => IconData::LUCIDE_LIST,
        }
    }

    pub const fn secondary_label(self) -> &'static str {
        match self {
            Self::Overview => "Summary",
            Self::Skills => "Performance",
            _ => self.label(),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Activity => "Activity",
            Self::Vocabulary => "Vocabulary",
            Self::Characters => "Characters & radicals",
            Self::Grammar => "Grammar",
            Self::Skills => "Skills",
            Self::Games => "Games",
            Self::Review => "Review",
            Self::History => "History",
            Self::Insights => "Insights",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Activity => "activity",
            Self::Vocabulary => "vocabulary",
            Self::Characters => "characters",
            Self::Grammar => "grammar",
            Self::Skills => "skills",
            Self::Games => "games",
            Self::Review => "review",
            Self::History => "history",
            Self::Insights => "insights",
        }
    }

    pub const fn explorer(self) -> bool {
        matches!(
            self,
            Self::Vocabulary | Self::Characters | Self::Grammar | Self::Review | Self::History
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EvidenceView {
    #[default]
    Observations,
    Recognition,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CharacterKind {
    #[default]
    Hanzi,
    Radical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReviewSubject {
    #[default]
    Vocabulary,
    Hanzi,
}

pub type HistoryCursor = (i64, String);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DashboardState {
    pub tab: DashboardTab,
    pub days: u16,
    pub view: EvidenceView,
    pub character_kind: CharacterKind,
    pub review_subject: ReviewSubject,
    pub page: usize,
    pub cursors: Vec<Option<HistoryCursor>>,
    pub revision: u64,
}

impl DashboardState {
    pub fn cursor(&self) -> Option<HistoryCursor> {
        self.cursors.last().cloned().flatten()
    }

    pub const fn domain(&self) -> Option<&'static str> {
        match self.tab {
            DashboardTab::Vocabulary => Some("vocabulary"),
            DashboardTab::Characters => Some(match self.character_kind {
                CharacterKind::Hanzi => "hanzi",
                CharacterKind::Radical => "radical",
            }),
            DashboardTab::Grammar => Some("grammar"),
            DashboardTab::Review => Some(match self.review_subject {
                ReviewSubject::Vocabulary => "vocabulary",
                ReviewSubject::Hanzi => "hanzi",
            }),
            _ => None,
        }
    }

    pub const fn supports_recognition(&self) -> bool {
        matches!(self.tab, DashboardTab::Vocabulary | DashboardTab::Review)
            || matches!(
                (self.tab, self.character_kind),
                (DashboardTab::Characters, CharacterKind::Hanzi)
            )
    }

    fn first_page(&mut self) {
        self.page = 0;
        self.cursors.clear();
    }
}

pub enum DashboardAction {
    Section(DashboardTab),
    Period(u16),
    View(EvidenceView),
    Characters(CharacterKind),
    ReviewSubject(ReviewSubject),
    Next(Option<HistoryCursor>),
    Previous,
    First,
    Refresh,
}

impl Reducible for DashboardState {
    type Action = DashboardAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            DashboardAction::Section(tab) => {
                next.tab = tab;
                next.view = EvidenceView::Observations;
                next.first_page();
            }
            DashboardAction::Period(days) => {
                if !matches!(days, 0 | 30 | 90) {
                    return self;
                }
                next.days = days;
                next.first_page();
            }
            DashboardAction::View(view) => {
                if view == EvidenceView::Recognition && !next.supports_recognition() {
                    return self;
                }
                next.view = view;
                next.first_page();
            }
            DashboardAction::ReviewSubject(subject) => {
                next.review_subject = subject;
                next.first_page();
            }
            DashboardAction::Characters(kind) => {
                next.character_kind = kind;
                next.view = EvidenceView::Observations;
                next.first_page();
            }
            DashboardAction::Next(cursor) => {
                if !next.tab.explorer() || next.page >= 100_000 {
                    return self;
                }
                if next.tab == DashboardTab::History && cursor.is_none() {
                    return self;
                }
                next.page += 1;
                next.cursors.push(cursor);
            }
            DashboardAction::Previous => {
                next.page = next.page.saturating_sub(1);
                next.cursors.pop();
            }
            DashboardAction::First => next.first_page(),
            DashboardAction::Refresh => {
                next.first_page();
                next.revision = next.revision.wrapping_add(1);
            }
        }
        Rc::new(next)
    }
}
