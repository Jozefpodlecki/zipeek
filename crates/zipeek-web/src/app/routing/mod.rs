use crate::courses::authored_grammar_title_for_slug;
use crate::dictionary::BrowseDetail;

use yew::*;
use yew_router::{Routable, prelude::Redirect};

use crate::app::not_found::NotFound;
use crate::app::stage_transition::{StageAnimation, StageEntrance};
use crate::courses::AuthoredGrammarLessonPage;
use crate::courses::CharactersCoursePage;
use crate::courses::CourseLessonPage;
use crate::courses::CoursesPage;
use crate::courses::GrammarAssessmentPage;
use crate::courses::GrammarExpandedLessonPage;
use crate::courses::PinyinCoursePage;
use crate::courses::VocabularyCoursePage;
use crate::dictionary::Browse;
use crate::dictionary::BrowseProvider;
use crate::dictionary::Discover;
use crate::documents::DocsPage;
use crate::games::ClassifierMarketPage;
use crate::games::CloudMatchPage;
use crate::games::CrosswordPage;
use crate::games::DialogueQuestPage;
use crate::games::GamesPage;
use crate::games::IconPairsPage;
use crate::games::ListeningNavigatorPage;
use crate::games::MarketBargainPage;
use crate::games::ProvinceQuestPage;
use crate::games::RadicalForgePage;
use crate::games::SentenceRelayPage;
use crate::games::TimeWeaverPage;
use crate::games::ToneDetectivePage;
use crate::hanzi::RecognizeHanziPage;
use crate::hanzi::WriteHanziPage;
use crate::home::Home;
use crate::platform::diagnostics::DebugPage;
use crate::practice::LocalPracticeSession;
use crate::practice::PracticeSetup;
use crate::profile::ProfilePage;
use crate::settings::SettingsPage;
use crate::speech::RecordPage;
use crate::statistics::StatsPage;
use crate::translation::SentencesPage;
use crate::word_sets::WordSetsProvider;

mod game;
pub use game::GameId;

#[derive(Debug, Clone, PartialEq, Routable)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/sentences")]
    Sentences,
    #[at("/record")]
    Record,
    #[at("/discover")]
    Discover,
    #[at("/practice")]
    PracticeSetup,
    #[at("/practice/session/:id")]
    LocalPracticeSession { id: String },
    #[at("/games")]
    Games,
    #[at("/games/:slug")]
    Game { slug: String },
    #[at("/recognize-hanzi")]
    RecognizeHanzi,
    #[at("/write-hanzi")]
    WriteHanzi,
    #[at("/translate-sentence")]
    TranslateSentence,
    #[at("/browse")]
    Browse,
    #[at("/browse/:id")]
    BrowseEntry { id: i32 },
    #[at("/themes")]
    Themes,
    #[at("/courses")]
    Courses,
    #[at("/courses/grammar")]
    GrammarCourse,
    #[at("/courses/vocabulary")]
    VocabularyCourse,
    #[at("/courses/characters")]
    CharactersCourse,
    #[at("/courses/grammar/topic/:region")]
    GrammarExpanded { region: usize },
    #[at("/courses/grammar/assessment/:course")]
    GrammarAssessment { course: String },
    #[at("/courses/grammar/:slug")]
    GrammarLesson { slug: String },
    #[at("/courses/pinyin")]
    PinyinCourse,
    #[at("/courses/pinyin/:lesson")]
    CourseLesson { lesson: String },
    #[at("/stats")]
    Stats,
    #[at("/settings")]
    Settings,
    #[at("/debug")]
    Debug,
    #[at("/docs")]
    Docs,
    #[at("/docs/:file")]
    DocsArticle { file: String },
    #[at("/profile")]
    Profile,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: Route) -> Html {
    let page = match routes {
        Route::Home => html! { <Home /> },
        Route::Sentences => html! { <SentencesPage /> },
        Route::Discover => html! {
            <WordSetsProvider>
                <Discover />
            </WordSetsProvider>
        },
        Route::Record => html! { <RecordPage /> },
        Route::PracticeSetup => html! { <WordSetsProvider><PracticeSetup /></WordSetsProvider> },
        Route::LocalPracticeSession { id } => {
            html! { <StageEntrance animation={StageAnimation::FadeEntrance}><LocalPracticeSession key={id.clone()} id={id.clone()} /></StageEntrance> }
        }
        Route::RecognizeHanzi => {
            html! { <WordSetsProvider><RecognizeHanziPage /></WordSetsProvider> }
        }
        Route::WriteHanzi => html! { <WordSetsProvider>
            <WriteHanziPage />
        </WordSetsProvider> },
        Route::Games => html! { <GamesPage /> },
        Route::Game { slug } => match GameId::from_slug(&slug) {
            Some(GameId::ProvinceQuest) => html! { <ProvinceQuestPage /> },
            Some(GameId::IconPairs) => html! { <IconPairsPage /> },
            Some(GameId::TimeWeaver) => html! { <TimeWeaverPage /> },
            Some(GameId::ToneDetective) => html! { <ToneDetectivePage /> },
            Some(GameId::CloudMatch) => {
                html! { <WordSetsProvider><CloudMatchPage /></WordSetsProvider> }
            }
            Some(GameId::Crosswords) => html! { <CrosswordPage /> },
            Some(GameId::ClassifierMarket) => {
                html! { <WordSetsProvider><ClassifierMarketPage /></WordSetsProvider> }
            }
            Some(GameId::ListeningNavigator) => {
                html! { <WordSetsProvider><ListeningNavigatorPage /></WordSetsProvider> }
            }
            Some(GameId::SentenceRelay) => {
                html! { <WordSetsProvider><SentenceRelayPage /></WordSetsProvider> }
            }
            Some(GameId::MarketBargain) => html! { <MarketBargainPage /> },
            Some(GameId::RadicalForge) => html! { <RadicalForgePage /> },
            Some(GameId::DialogueQuest) => {
                html! { <WordSetsProvider><DialogueQuestPage /></WordSetsProvider> }
            }
            None => html! { <NotFound /> },
        },
        Route::TranslateSentence => html! { <Redirect<Route> to={Route::Sentences} /> },
        route @ (Route::Browse | Route::BrowseEntry { .. }) => {
            let content = match route {
                Route::BrowseEntry { id } => html! {
                    <StageEntrance><BrowseDetail key={id.to_string()} id={id} /></StageEntrance>
                },
                _ => html! { <Browse /> },
            };
            html! {
                <BrowseProvider>
                    <WordSetsProvider>
                        {content}
                    </WordSetsProvider>
                </BrowseProvider>
            }
        }
        Route::Themes => html! { <Redirect<Route> to={Route::Settings} /> },
        Route::Courses => html! { <Redirect<Route> to={Route::VocabularyCourse} /> },
        Route::GrammarCourse => html! { <CoursesPage /> },
        Route::CharactersCourse => html! { <CharactersCoursePage /> },
        Route::VocabularyCourse => {
            html! { <WordSetsProvider><VocabularyCoursePage /></WordSetsProvider> }
        }
        Route::GrammarLesson { slug } => {
            html! { <AuthoredGrammarLessonPage key={slug.clone()} slug={slug.clone()} /> }
        }
        Route::GrammarExpanded { region } => {
            html! { <GrammarExpandedLessonPage region={region} /> }
        }
        Route::GrammarAssessment { course } => {
            html! { <GrammarAssessmentPage key={course.clone()} course={course.clone()} /> }
        }
        Route::PinyinCourse => html! { <PinyinCoursePage /> },
        Route::CourseLesson { lesson } => html! { <CourseLessonPage
            lesson={lesson}
        /> },
        Route::Settings => html! { <SettingsPage /> },
        Route::Stats => html! { <StatsPage /> },
        Route::Debug => {
            if cfg!(debug_assertions) {
                html! { <DebugPage /> }
            } else {
                html! { <NotFound /> }
            }
        }
        Route::Docs | Route::DocsArticle { .. } => html! { <DocsPage /> },
        Route::Profile => html! {
            <WordSetsProvider>
                <ProfilePage />
            </WordSetsProvider>
        },
        Route::NotFound => html! { <NotFound /> },
    };
    page
}

impl Route {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Sentences => "Sentences",
            Self::Discover => "Discover",
            Self::Record => "Record",
            Self::PracticeSetup => "Practice",
            Self::LocalPracticeSession { .. } => "Practice session",
            Self::Browse | Self::BrowseEntry { .. } => "Browse",
            Self::Profile => "Profile",
            Self::Themes => "Themes",
            Self::Courses => "Courses",
            Self::GrammarCourse => "Grammar courses",
            Self::VocabularyCourse => "Vocabulary courses",
            Self::CharactersCourse => "Characters & Radicals",
            Self::PinyinCourse => "Pinyin & Pronunciation",
            Self::CourseLesson { .. } => "Pinyin lesson",
            Self::GrammarLesson { slug } => {
                authored_grammar_title_for_slug(slug).unwrap_or("Grammar lesson")
            }
            Self::GrammarExpanded { .. } => "Grammar lesson",
            Self::GrammarAssessment { .. } => "Grammar assessment",
            Self::Settings => "Settings",
            Self::Stats => "Statistics",
            Self::Debug => "Debug",
            Self::Docs | Self::DocsArticle { .. } => "Documentation",
            Self::TranslateSentence => "Sentences",
            Self::RecognizeHanzi => "Recognize Hanzi",
            Self::WriteHanzi => "Write Hanzi",
            Self::Games => "Games",
            Self::Game { slug } => GameId::from_slug(slug).map_or("Page not found", GameId::title),
            Self::NotFound => "Page not found",
        }
    }
}
mod hooks;

pub use hooks::use_required_navigator;
