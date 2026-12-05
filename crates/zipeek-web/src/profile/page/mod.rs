mod character_sets;
mod drawer;
mod excluded_words;
mod hsk;

use self::{
    character_sets::ProfileCharacterSets, drawer::DrawerPreferences, excluded_words::ExcludedWords,
    hsk::HskSettings,
};
use crate::dictionary::WordSetsBackupPage;
use crate::sentence_bank::SentenceSetsPage;
use crate::word_sets::WordSetsPage;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileTab {
    WordSets,
    CharacterSets,
    SentenceSets,
    ExcludedWords,
    Hsk,
    Drawer,
    Backup,
}

impl ProfileTab {
    const ALL: [Self; 7] = [
        Self::WordSets,
        Self::CharacterSets,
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
            Self::CharacterSets => "Character Sets",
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
            Self::SentenceSets => "profile-tab-sentence-sets",
            Self::ExcludedWords => "profile-tab-excluded-words",
            Self::Hsk => "profile-tab-hsk",
            Self::Drawer => "profile-tab-drawer",
        }
    }

    const fn next(self) -> Self {
        match self {
            Self::WordSets => Self::CharacterSets,
            Self::CharacterSets => Self::SentenceSets,
            Self::SentenceSets => Self::ExcludedWords,
            Self::ExcludedWords => Self::Hsk,
            Self::Hsk => Self::Drawer,
            Self::Drawer => Self::Backup,
            Self::Backup => Self::WordSets,
        }
    }

    const fn previous(self) -> Self {
        match self {
            Self::WordSets => Self::Backup,
            Self::Backup => Self::Drawer,
            Self::CharacterSets => Self::WordSets,
            Self::ExcludedWords => Self::SentenceSets,
            Self::SentenceSets => Self::CharacterSets,
            Self::Hsk => Self::ExcludedWords,
            Self::Drawer => Self::Hsk,
        }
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
                <h1 class="text-2xl font-bold">{"Profile"}</h1>
            </header>
            <div
                role="tablist"
                aria-label="Profile settings"
                class="grid grid-cols-2 gap-1 rounded-xl border border-line bg-surface p-1 sm:grid-cols-3 lg:grid-cols-7"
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
                    ProfileTab::WordSets => html! { <WordSetsPage /> },
                    ProfileTab::Backup => html! { <WordSetsBackupPage /> },
                    ProfileTab::CharacterSets => html! { <ProfileCharacterSets /> },
                    ProfileTab::SentenceSets => html! { <SentenceSetsPage /> },
                    ProfileTab::ExcludedWords => html! { <ExcludedWords /> },
                    ProfileTab::Hsk => html! { <HskSettings /> },
                    ProfileTab::Drawer => html! { <DrawerPreferences /> },
                }}
            </div>
        </section>
    }
}
