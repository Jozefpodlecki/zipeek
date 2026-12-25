use std::rc::Rc;
use zipeek_ui::typography::Typography;
mod acquisition_backup;
mod collections;
mod drawer;
mod excluded_words;
mod hsk;
mod navigation;

use self::{
    acquisition_backup::AcquisitionBackupPanel, collections::AcquiredCollections,
    drawer::DrawerPreferences, excluded_words::ExcludedWords, hsk::HskSettings,
};
use crate::dictionary::WordSetsBackupPage;
use crate::sentence_bank::SentenceSetsPage;
use collections::WordSetsPage;
use yew::prelude::*;
use zipeek_core::material::AcquisitionKind;

use navigation::{NavigationItem, NavigationRow};
use yew_icons::IconData;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileSection {
    Sets,
    Learning,
    Drawer,
    Backup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileTab {
    WordSets,
    CharacterSets,
    RadicalSets,
    GrammarSets,
    PinyinSets,
    SentenceSets,
    ExcludedWords,
    Hsk,
    Drawer,
    Backup,
}

impl ProfileSection {
    const ALL: [Self; 4] = [Self::Sets, Self::Learning, Self::Drawer, Self::Backup];
    fn item(self) -> NavigationItem {
        let (key, label, icon) = match self {
            Self::Sets => ("sets", "Sets", IconData::LUCIDE_LAYERS),
            Self::Learning => ("learning", "Learning", IconData::LUCIDE_GRADUATION_CAP),
            Self::Drawer => ("drawer", "Drawer Menu", IconData::LUCIDE_MENU),
            Self::Backup => ("backup", "Backup & Restore", IconData::LUCIDE_DATABASE),
        };
        NavigationItem { key, label, icon }
    }
    fn tabs(self) -> &'static [ProfileTab] {
        match self {
            Self::Sets => &[
                ProfileTab::WordSets,
                ProfileTab::CharacterSets,
                ProfileTab::RadicalSets,
                ProfileTab::GrammarSets,
                ProfileTab::PinyinSets,
                ProfileTab::SentenceSets,
            ],
            Self::Learning => &[ProfileTab::Hsk, ProfileTab::ExcludedWords],
            _ => &[],
        }
    }
}

impl ProfileTab {
    fn item(self) -> NavigationItem {
        let (key, label, icon) = match self {
            Self::WordSets => ("word-sets", "Words", IconData::LUCIDE_BOOK_OPEN),
            Self::CharacterSets => ("character-sets", "Hanzi", IconData::LUCIDE_LANGUAGES),
            Self::RadicalSets => ("radical-sets", "Radicals", IconData::LUCIDE_PUZZLE),
            Self::GrammarSets => ("grammar-sets", "Grammar", IconData::LUCIDE_LIST_ORDERED),
            Self::PinyinSets => ("pinyin-sets", "Pinyin", IconData::LUCIDE_VOLUME_2),
            Self::SentenceSets => (
                "sentence-sets",
                "Sentences",
                IconData::LUCIDE_MESSAGE_CIRCLE,
            ),
            Self::Hsk => ("hsk", "HSK", IconData::LUCIDE_GRADUATION_CAP),
            Self::ExcludedWords => ("excluded-words", "Excluded Words", IconData::LUCIDE_X),
            Self::Drawer => ("drawer", "Drawer Menu", IconData::LUCIDE_MENU),
            Self::Backup => ("backup", "Backup & Restore", IconData::LUCIDE_DATABASE),
        };
        NavigationItem { key, label, icon }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProfileNavigation {
    section: ProfileSection,
    sets: ProfileTab,
    learning: ProfileTab,
}

impl Default for ProfileNavigation {
    fn default() -> Self {
        Self {
            section: ProfileSection::Sets,
            sets: ProfileTab::WordSets,
            learning: ProfileTab::Hsk,
        }
    }
}

impl ProfileNavigation {
    fn active(self) -> ProfileTab {
        match self.section {
            ProfileSection::Sets => self.sets,
            ProfileSection::Learning => self.learning,
            ProfileSection::Drawer => ProfileTab::Drawer,
            ProfileSection::Backup => ProfileTab::Backup,
        }
    }
    fn select(&mut self, tab: ProfileTab) {
        if ProfileSection::Sets.tabs().contains(&tab) {
            self.section = ProfileSection::Sets;
            self.sets = tab;
        } else if ProfileSection::Learning.tabs().contains(&tab) {
            self.section = ProfileSection::Learning;
            self.learning = tab;
        }
    }
}

enum NavigationAction {
    Section(ProfileSection),
    Tab(ProfileTab),
}

impl Reducible for ProfileNavigation {
    type Action = NavigationAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = *self;
        match action {
            NavigationAction::Section(section) => next.section = section,
            NavigationAction::Tab(tab) => {
                if next.section.tabs().contains(&tab) {
                    next.select(tab);
                }
            }
        }
        Rc::new(next)
    }
}

#[function_component(ProfilePage)]
pub fn profile_page() -> Html {
    let navigation = use_reducer_eq(ProfileNavigation::default);
    let section = navigation.section;
    let active = navigation.active();
    let on_section = {
        let navigation = navigation.clone();
        Callback::from(move |key: &'static str| {
            if let Some(section) = ProfileSection::ALL
                .into_iter()
                .find(|section| section.item().key == key)
            {
                navigation.dispatch(NavigationAction::Section(section));
            }
        })
    };
    let on_tab = {
        let navigation = navigation.clone();
        Callback::from(move |key: &'static str| {
            let tab = [ProfileSection::Sets, ProfileSection::Learning]
                .into_iter()
                .flat_map(ProfileSection::tabs)
                .copied()
                .find(|tab| tab.item().key == key);
            if let Some(tab) = tab {
                navigation.dispatch(NavigationAction::Tab(tab));
            }
        })
    };
    let has_subtabs = !section.tabs().is_empty();
    let content = match active {
        ProfileTab::WordSets => html! { <WordSetsPage /> },
        ProfileTab::Backup => html! {
            <div class="space-y-5">
                <AcquisitionBackupPanel />
                <WordSetsBackupPage />
            </div>
        },
        ProfileTab::CharacterSets => {
            html! {
                <AcquiredCollections
                    key="character"
                    kind={AcquisitionKind::Character}
                />
            }
        }
        ProfileTab::RadicalSets => {
            html! {
                <AcquiredCollections
                    key="radical"
                    kind={AcquisitionKind::Radical}
                />
            }
        }
        ProfileTab::GrammarSets => {
            html! {
                <AcquiredCollections
                    key="grammar"
                    kind={AcquisitionKind::Grammar}
                />
            }
        }
        ProfileTab::PinyinSets => {
            html! {
                <AcquiredCollections
                    key="pinyin"
                    kind={AcquisitionKind::Pinyin}
                />
            }
        }
        ProfileTab::SentenceSets => html! { <SentenceSetsPage /> },
        ProfileTab::ExcludedWords => html! { <ExcludedWords /> },
        ProfileTab::Hsk => html! { <HskSettings /> },
        ProfileTab::Drawer => html! { <DrawerPreferences /> },
    };
    let primary_items = ProfileSection::ALL
        .into_iter()
        .map(ProfileSection::item)
        .collect::<Vec<_>>();
    let secondary_items = section
        .tabs()
        .iter()
        .copied()
        .map(ProfileTab::item)
        .collect::<Vec<_>>();
    html! {
        <section
            data-component="profile-page"
            class="mx-auto flex w-full min-w-0 max-w-7xl flex-col gap-3 py-3 sm:gap-4 sm:py-4"
        >
            <header>
                <h1 class={Typography::PageTitleCompact.class()}>{"Profile"}</h1>
            </header>
            <NavigationRow
                items={primary_items}
                selected={section.item().key}
                primary=true
                on_select={on_section}
            />
            <div
                id="profile-section-panel"
                role="tabpanel"
                aria-labelledby={format!("profile-section-{}", section.item().key)}
                tabindex={if has_subtabs { "-1" } else { "0" }}
                class="min-w-0 space-y-3"
            >
                if has_subtabs {
                    <NavigationRow
                        key={section.item().key}
                        items={secondary_items}
                        selected={active.item().key}
                        primary=false
                        on_select={on_tab}
                    />
                    <div
                        id="profile-tab-panel"
                        role="tabpanel"
                        aria-labelledby={format!("profile-tab-{}", active.item().key)}
                        tabindex="0"
                    >{content}</div>
                } else {
                    {content}
                }
            </div>
        </section>
    }
}
