use zipeek_browser::time::LearningClock;
use chrono::{Datelike, Duration, NaiveDate, Utc};
use std::rc::Rc;
use yew::Reducible;
use yew_icons::IconData;
use zipeek_db::learning::queries::{
    HistoryCategory, HistoryFilter, HistoryOrigin, HistoryPageSize, HistoryWeek, PAGE_SIZE,
};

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

    pub const fn icon(self) -> IconData {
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
    pub history_filter: HistoryFilter,
    pub history_week: Option<NaiveDate>,
    pub history_page_size: HistoryPageSize,
    pub history_anchor: Option<HistoryCursor>,
}

impl DashboardState {
    pub fn initial() -> Self {
        let now = Utc::now();
        let today = LearningClock::capture(now.timestamp_millis())
            .ok()
            .and_then(|time| NaiveDate::parse_from_str(&time.local_date, "%Y-%m-%d").ok())
            .unwrap_or_else(|| now.date_naive());
        Self {
            history_week: Some(
                today - Duration::days(i64::from(today.weekday().num_days_from_monday())),
            ),
            ..Self::default()
        }
    }

    pub fn week(&self) -> Option<HistoryWeek> {
        let start = self.history_week?;
        let end = start.checked_add_signed(Duration::days(6))?;
        Some(HistoryWeek {
            start: start.format("%Y-%m-%d").to_string(),
            end: end.format("%Y-%m-%d").to_string(),
        })
    }

    pub fn cursor(&self) -> Option<HistoryCursor> {
        self.cursors.last().cloned().flatten()
    }

    pub const fn page_size(&self) -> usize {
        if matches!(self.tab, DashboardTab::History) {
            self.history_page_size.limit()
        } else {
            PAGE_SIZE
        }
    }

    pub fn page_request(&self) -> Self {
        let mut request = self.clone();
        if request.tab == DashboardTab::History {
            request.history_week = None;
        }
        request
    }

    pub fn same_history_scope(&self, other: &Self) -> bool {
        self.tab == DashboardTab::History
            && other.tab == DashboardTab::History
            && self.days == other.days
            && self.history_filter == other.history_filter
            && self.history_page_size == other.history_page_size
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

    fn reset_pages(&mut self) {
        self.first_page();
        self.history_anchor = None;
    }
}

pub enum DashboardAction {
    Section(DashboardTab),
    Period(u16),
    View(EvidenceView),
    Characters(CharacterKind),
    ReviewSubject(ReviewSubject),
    HistoryCategory(HistoryCategory),
    HistoryOrigin(HistoryOrigin),
    HistoryWeekShift(i64),
    HistoryDay(Option<NaiveDate>),
    HistorySearch(String),
    HistoryPageSize(HistoryPageSize),
    Next {
        cursor: Option<HistoryCursor>,
        newest: Option<HistoryCursor>,
    },
    HistoryChanged,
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
                next.reset_pages();
            }
            DashboardAction::Period(days) => {
                if !matches!(days, 0 | 30 | 90) {
                    return self;
                }
                next.days = days;
                next.reset_pages();
            }
            DashboardAction::View(view) => {
                if view == EvidenceView::Recognition && !next.supports_recognition() {
                    return self;
                }
                next.view = view;
                next.reset_pages();
            }
            DashboardAction::ReviewSubject(subject) => {
                next.review_subject = subject;
                next.reset_pages();
            }
            DashboardAction::Characters(kind) => {
                next.character_kind = kind;
                next.view = EvidenceView::Observations;
                next.reset_pages();
            }
            DashboardAction::HistoryCategory(category) => {
                if next.tab != DashboardTab::History || next.history_filter.category == category {
                    return self;
                }
                next.history_filter.category = category;
                next.reset_pages();
            }
            DashboardAction::HistoryOrigin(origin) => {
                if next.tab != DashboardTab::History || next.history_filter.origin == origin {
                    return self;
                }
                next.history_filter.origin = origin;
                next.reset_pages();
            }
            DashboardAction::HistoryWeekShift(direction) => {
                if next.tab != DashboardTab::History || !matches!(direction, -1 | 1) {
                    return self;
                }
                let Some(week) = next
                    .history_week
                    .and_then(|start| start.checked_add_signed(Duration::weeks(direction)))
                else {
                    return self;
                };
                if !(1..=9998).contains(&week.year()) {
                    return self;
                }
                next.history_week = Some(week);
                if next.history_filter.day.take().is_some() {
                    next.reset_pages();
                }
            }
            DashboardAction::HistoryDay(day) => {
                if next.tab != DashboardTab::History {
                    return self;
                }
                if let Some(date) = day {
                    if !next
                        .history_week
                        .is_some_and(|start| (0..7).contains(&(date - start).num_days()))
                    {
                        return self;
                    }
                }
                let day = day.map(|date| date.format("%Y-%m-%d").to_string());
                if next.history_filter.day == day {
                    return self;
                }
                next.history_filter.day = day;
                next.reset_pages();
            }
            DashboardAction::HistorySearch(search) => {
                let search = search.trim();
                if next.tab != DashboardTab::History
                    || search.chars().count() > 256
                    || search.chars().any(char::is_control)
                    || next.history_filter.search == search
                {
                    return self;
                }
                next.history_filter.search = search.to_owned();
                next.reset_pages();
            }
            DashboardAction::HistoryPageSize(size) => {
                if next.tab != DashboardTab::History || next.history_page_size == size {
                    return self;
                }
                next.history_page_size = size;
                next.reset_pages();
            }
            DashboardAction::Next { cursor, newest } => {
                if !next.tab.explorer() || next.page >= 100_000 {
                    return self;
                }
                if next.tab == DashboardTab::History {
                    if cursor.is_none() || newest.is_none() {
                        return self;
                    }
                    if next.history_anchor.is_none() {
                        next.history_anchor = newest;
                    }
                }
                next.page += 1;
                next.cursors.push(cursor);
            }
            DashboardAction::Previous => {
                next.page = next.page.saturating_sub(1);
                next.cursors.pop();
            }
            DashboardAction::First => next.first_page(),
            DashboardAction::HistoryChanged => {
                if next.tab != DashboardTab::History || next.history_anchor.is_none() {
                    return self;
                }
                next.reset_pages();
            }
            DashboardAction::Refresh => {
                next.reset_pages();
                next.revision = next.revision.wrapping_add(1);
            }
        }
        Rc::new(next)
    }
}
