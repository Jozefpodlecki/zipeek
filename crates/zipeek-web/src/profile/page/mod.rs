use zipeek_ui::typography::Typography;
mod acquisition_backup;
mod collections;
mod drawer;
mod excluded_words;
mod hsk;

use self::{
    acquisition_backup::AcquisitionBackupPanel, collections::AcquiredCollections, drawer::DrawerPreferences, excluded_words::ExcludedWords,
    hsk::HskSettings,
};
use crate::dictionary::WordSetsBackupPage;
use crate::sentence_bank::SentenceSetsPage;
use crate::word_sets::WordSetsPage;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};
use yew::prelude::*;
use zipeek_core::material::AcquisitionKind;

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

impl ProfileTab {
    const ALL: [Self; 10] = [
        Self::WordSets,
        Self::CharacterSets,
        Self::RadicalSets,
        Self::GrammarSets,
        Self::PinyinSets,
        Self::SentenceSets,
        Self::ExcludedWords,
        Self::Hsk,
        Self::Drawer,
        Self::Backup,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::WordSets => "Word Sets",
            Self::Backup => "Backup & Restore",
            Self::CharacterSets => "Hanzi Sets",
            Self::RadicalSets => "Radical Sets",
            Self::GrammarSets => "Grammar Sets",
            Self::PinyinSets => "Pinyin Sets",
            Self::SentenceSets => "Sentence Sets",
            Self::ExcludedWords => "Excluded Words",
            Self::Hsk => "HSK",
            Self::Drawer => "Drawer Menu",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::WordSets => "word-sets",
            Self::Backup => "backup",
            Self::CharacterSets => "character-sets",
            Self::RadicalSets => "radical-sets",
            Self::GrammarSets => "grammar-sets",
            Self::PinyinSets => "pinyin-sets",
            Self::SentenceSets => "sentence-sets",
            Self::ExcludedWords => "excluded-words",
            Self::Hsk => "hsk",
            Self::Drawer => "drawer",
        }
    }

    const fn id(self) -> &'static str {
        match self {
            Self::WordSets => "profile-tab-word-sets",
            Self::Backup => "profile-tab-backup",
            Self::CharacterSets => "profile-tab-character-sets",
            Self::RadicalSets => "profile-tab-radical-sets",
            Self::GrammarSets => "profile-tab-grammar-sets",
            Self::PinyinSets => "profile-tab-pinyin-sets",
            Self::SentenceSets => "profile-tab-sentence-sets",
            Self::ExcludedWords => "profile-tab-excluded-words",
            Self::Hsk => "profile-tab-hsk",
            Self::Drawer => "profile-tab-drawer",
        }
    }

    fn next(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or_default();
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    fn previous(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or_default();
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Properties, PartialEq)]
struct ProfileTabButtonProps {
    tab: ProfileTab,
    selected: bool,
    on_select: Callback<ProfileTab>,
}

#[function_component(ProfileTabButton)]
fn profile_tab_button(props: &ProfileTabButtonProps) -> Html {
    let on_click = {
        let on_select = props.on_select.clone();
        let tab = props.tab;
        Callback::from(move |_| on_select.emit(tab))
    };

    let on_keydown = {
        let on_select = props.on_select.clone();
        let tab = props.tab;
        Callback::from(move |event: KeyboardEvent| {
            let (selected, movement) = match event.key().as_str() {
                "ArrowRight" => (tab.next(), TabFocusMovement::Next),
                "ArrowLeft" => (tab.previous(), TabFocusMovement::Previous),
                "Home" => (ProfileTab::WordSets, TabFocusMovement::First),
                "End" => (ProfileTab::Backup, TabFocusMovement::Last),
                _ => return,
            };
            event.prevent_default();
            on_select.emit(selected);
            focus_profile_tab(&event, movement);
        })
    };

    html! {
        <button
            id={props.tab.id()}
            type="button"
            role="tab"
            data-tab={props.tab.key()}
            aria-controls="profile-tab-panel"
            aria-selected={props.selected.to_string()}
            tabindex={if props.selected { "0" } else { "-1" }}
            class={classes!(
                "min-h-11", "rounded-lg", "px-2", "text-sm", "font-semibold",
                if props.selected {
                    classes!("bg-brand-action", "text-white")
                } else {
                    classes!("text-muted", "hover:bg-raised")
                }
            )}
            onclick={on_click}
            onkeydown={on_keydown}
        >
            {props.tab.label()}
        </button>
    }
}

enum TabFocusMovement {
    Next,
    Previous,
    First,
    Last,
}

fn focus_profile_tab(event: &KeyboardEvent, movement: TabFocusMovement) {
    let Some(current) = event
        .current_target()
        .and_then(|target| target.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Some(parent) = current.parent_element() else {
        return;
    };
    let destination = match movement {
        TabFocusMovement::Next => current
            .next_element_sibling()
            .or_else(|| parent.first_element_child()),
        TabFocusMovement::Previous => current
            .previous_element_sibling()
            .or_else(|| parent.last_element_child()),
        TabFocusMovement::First => parent.first_element_child(),
        TabFocusMovement::Last => parent.last_element_child(),
    };
    if let Some(button) = destination.and_then(|element| element.dyn_into::<HtmlElement>().ok()) {
        let _ = button.focus();
    }
}

#[function_component(ProfilePage)]
pub fn profile_page() -> Html {
    let tab = use_state(|| ProfileTab::WordSets);
    let on_select = {
        let tab = tab.clone();
        Callback::from(move |selected: ProfileTab| tab.set(selected))
    };

    html! {
        <section
            data-component="profile-page"
            class="mx-auto flex w-full max-w-7xl flex-col gap-5 py-4"
        >
            <header>
                <h1 class={Typography::PageTitleCompact.class()}>{"Profile"}</h1>
            </header>
            <div
                role="tablist"
                aria-label="Profile settings"
                class="grid grid-cols-2 gap-1 rounded-xl border border-line bg-surface p-1 sm:grid-cols-3 lg:grid-cols-5 xl:grid-cols-10"
            >
                {for ProfileTab::ALL.into_iter().map(|item| html! {
                    <ProfileTabButton
                        key={item.key()}
                        tab={item}
                        selected={*tab == item}
                        on_select={on_select.clone()}
                    />
                })}
            </div>
            <div
                id="profile-tab-panel"
                role="tabpanel"
                aria-labelledby={tab.id()}
                tabindex="0"
            >
                {match *tab {
                    ProfileTab::WordSets => html! {
                        <div class="space-y-5">
                            <AcquiredCollections key="vocabulary" kind={AcquisitionKind::Vocabulary} />
                            <WordSetsPage />
                        </div>
                    },
                    ProfileTab::Backup => html! { <div class="space-y-5"><AcquisitionBackupPanel /><WordSetsBackupPage /></div> },
                    ProfileTab::CharacterSets => html! { <AcquiredCollections key="character" kind={AcquisitionKind::Character} /> },
                    ProfileTab::RadicalSets => html! { <AcquiredCollections key="radical" kind={AcquisitionKind::Radical} /> },
                    ProfileTab::GrammarSets => html! { <AcquiredCollections key="grammar" kind={AcquisitionKind::Grammar} /> },
                    ProfileTab::PinyinSets => html! { <AcquiredCollections key="pinyin" kind={AcquisitionKind::Pinyin} /> },
                    ProfileTab::SentenceSets => html! { <SentenceSetsPage /> },
                    ProfileTab::ExcludedWords => html! { <ExcludedWords /> },
                    ProfileTab::Hsk => html! { <HskSettings /> },
                    ProfileTab::Drawer => html! { <DrawerPreferences /> },
                }}
            </div>
        </section>
    }
}
