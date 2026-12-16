use crate::courses::CoursesPage;
use crate::dictionary::BrowseDetail;

use yew::prelude::*;
use yew_router::{Routable, prelude::Redirect};
use zipeek_plugin_web::{PluginRoute, WorkspaceLayout};

use crate::app::not_found::NotFound;
use crate::app::product::with_web_plugins;
use crate::app::stage_transition::{StageAnimation, StageEntrance};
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
    #[at("/*path")]
    PluginPath { path: String },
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
        Route::PracticeSetup => html! {
            <WordSetsProvider>
                <PracticeSetup />
            </WordSetsProvider>
        },
        Route::LocalPracticeSession { id } => {
            html! {
                <StageEntrance animation={StageAnimation::FadeEntrance}>
                    <LocalPracticeSession
                        key={id.clone()}
                        id={id.clone()}
                    />
                </StageEntrance>
            }
        }
        route @ Route::PluginPath { .. } => route
            .plugin_route()
            .map_or_else(
                || html! { <NotFound /> },
                |route| {
                    let content = (route.render)();
                    if route.requires_word_sets {
                        html! { <WordSetsProvider>{content}</WordSetsProvider> }
                    } else {
                        content
                    }
                },
            ),
        Route::Games => html! { <GamesPage /> },
        Route::Game { slug } => match GameId::from_slug(&slug) {
            Some(GameId::ProvinceQuest) => html! { <ProvinceQuestPage /> },
            Some(GameId::IconPairs) => html! { <IconPairsPage /> },
            Some(GameId::TimeWeaver) => html! { <TimeWeaverPage /> },
            Some(GameId::ToneDetective) => html! { <ToneDetectivePage /> },
            Some(GameId::CloudMatch) => {
                html! {
                    <WordSetsProvider>
                        <CloudMatchPage />
                    </WordSetsProvider>
                }
            }
            Some(GameId::Crosswords) => html! { <CrosswordPage /> },
            Some(GameId::ClassifierMarket) => {
                html! {
                    <WordSetsProvider>
                        <ClassifierMarketPage />
                    </WordSetsProvider>
                }
            }
            Some(GameId::ListeningNavigator) => {
                html! {
                    <WordSetsProvider>
                        <ListeningNavigatorPage />
                    </WordSetsProvider>
                }
            }
            Some(GameId::SentenceRelay) => {
                html! {
                    <WordSetsProvider>
                        <SentenceRelayPage />
                    </WordSetsProvider>
                }
            }
            Some(GameId::MarketBargain) => html! { <MarketBargainPage /> },
            Some(GameId::RadicalForge) => html! { <RadicalForgePage /> },
            Some(GameId::DialogueQuest) => {
                html! {
                    <WordSetsProvider>
                        <DialogueQuestPage />
                    </WordSetsProvider>
                }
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
        Route::Courses => html! { <CoursesPage /> },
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
    pub fn plugin_route(&self) -> Option<&'static PluginRoute> {
        let Self::PluginPath { path } = self else {
            return None;
        };
        with_web_plugins(|registry| {
            registry
                .resolve_path(&format!("/{path}"))
                .map(|resolved| resolved.route)
        })
    }

    pub fn workspace(&self) -> WorkspaceLayout {
        self.plugin_route()
            .map_or(WorkspaceLayout::Standard, |route| route.workspace)
    }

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
            Self::Settings => "Settings",
            Self::Stats => "Statistics",
            Self::Debug => "Debug",
            Self::Docs | Self::DocsArticle { .. } => "Documentation",
            Self::TranslateSentence => "Sentences",
            Self::PluginPath { .. } => self
                .plugin_route()
                .map_or("Page not found", |route| route.title),
            Self::Games => "Games",
            Self::Game { slug } => GameId::from_slug(slug).map_or("Page not found", GameId::title),
            Self::NotFound => "Page not found",
        }
    }
}
mod hooks;

pub use hooks::use_required_navigator;
